// Copyright (C) 2026 Red Hat, Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0

use std::io::{Read, Write};
use std::sync::mpsc;

use tungstenite::Message;

use super::list::resolve_gateway;
use crate::config::Api;

pub fn run(
    api: &Api,
    sandbox_name: &str,
    command: &[String],
    gateway: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    run_terminal(api, sandbox_name, command, gateway, false)
}

pub fn run_terminal(
    api: &Api,
    sandbox_name: &str,
    command: &[String],
    gateway: Option<&str>,
    agent: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let gateway = resolve_gateway(api, sandbox_name, gateway)?;
    let mut path = format!("/api/gateways/{gateway}/sandboxes/{sandbox_name}/pty");
    if agent {
        path.push_str("?agent=true");
    }

    let (mut ws, _) = tungstenite::connect(api.websocket_request(&path)?)?;

    let cmd: Vec<&str> = if command.is_empty() {
        vec!["/bin/sh"]
    } else {
        command.iter().map(String::as_str).collect()
    };

    let (cols, rows) = term_size()?;
    let start_msg = serde_json::json!({
        "command": cmd,
        "cols": cols,
        "rows": rows,
    });
    ws.send(Message::Text(start_msg.to_string().into()))?;

    let _raw_guard = RawModeGuard::enable()?;

    if let tungstenite::stream::MaybeTlsStream::Plain(s) = ws.get_ref() {
        s.set_nonblocking(true)?;
    }

    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    // ponytail: on a Windows console std's stdin reads Ctrl+Z as end of file, which ends this
    // thread and so the keyboard input; read with ReadConsoleInputW if that matters
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        let mut buf = [0u8; 4096];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    });

    let mut stdout = std::io::stdout();
    let mut last_size = (cols, rows);

    loop {
        while let Ok(bytes) = rx.try_recv() {
            if ws.send(Message::Binary(bytes.into())).is_err() {
                return Ok(());
            }
        }

        if let Ok(size) = term_size() {
            if size != last_size {
                last_size = size;
                let msg = serde_json::json!({
                    "type": "resize",
                    "cols": size.0,
                    "rows": size.1,
                });
                let _ = ws.send(Message::Text(msg.to_string().into()));
            }
        }

        loop {
            match ws.read() {
                Ok(Message::Binary(data)) => {
                    stdout.write_all(&data)?;
                    stdout.flush()?;
                }
                Ok(Message::Text(text)) => {
                    if let Ok(msg) = serde_json::from_str::<serde_json::Value>(&text) {
                        match msg.get("type").and_then(|t| t.as_str()) {
                            Some("exit") => {
                                let code =
                                    msg.get("exitCode").and_then(|c| c.as_i64()).unwrap_or(0);
                                drop(_raw_guard);
                                if code != 0 {
                                    std::process::exit(code as i32);
                                }
                                return Ok(());
                            }
                            Some("error") => {
                                let err = msg
                                    .get("error")
                                    .and_then(|e| e.as_str())
                                    .unwrap_or("unknown");
                                drop(_raw_guard);
                                return Err(err.to_string().into());
                            }
                            _ => {}
                        }
                    }
                }
                Ok(Message::Close(_)) => return Ok(()),
                Err(tungstenite::Error::Io(ref e))
                    if e.kind() == std::io::ErrorKind::WouldBlock =>
                {
                    break;
                }
                Err(_) => return Ok(()),
                _ => {}
            }
        }

        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn term_size() -> Result<(u16, u16), Box<dyn std::error::Error>> {
    Ok(crossterm::terminal::size()?)
}

/// Puts the terminal in raw mode, and restores it when dropped.
#[cfg(unix)]
struct RawModeGuard;

#[cfg(unix)]
impl RawModeGuard {
    fn enable() -> Result<Self, Box<dyn std::error::Error>> {
        crossterm::terminal::enable_raw_mode()?;
        Ok(RawModeGuard)
    }
}

#[cfg(unix)]
impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
    }
}

/// Puts the console in raw mode with VT sequences on both sides, and restores it when dropped.
#[cfg(windows)]
struct RawModeGuard {
    /// (standard handle, mode to restore) of stdin then stdout
    saved: [(windows_sys::Win32::Foundation::HANDLE, u32); 2],
}

#[cfg(windows)]
impl RawModeGuard {
    fn enable() -> Result<Self, Box<dyn std::error::Error>> {
        use windows_sys::Win32::System::Console::{
            GetConsoleMode, GetStdHandle, SetConsoleMode, DISABLE_NEWLINE_AUTO_RETURN,
            ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT,
            ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_INPUT_HANDLE,
            STD_OUTPUT_HANDLE,
        };

        let stdin = unsafe { GetStdHandle(STD_INPUT_HANDLE) };
        let stdout = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
        let (mut stdin_mode, mut stdout_mode) = (0, 0);
        if unsafe { GetConsoleMode(stdin, &mut stdin_mode) } == 0
            || unsafe { GetConsoleMode(stdout, &mut stdout_mode) } == 0
        {
            return Err("standard input and output must be a console".into());
        }
        // the guard exists before any change, so a failure below restores what was already set
        let guard = RawModeGuard {
            saved: [(stdin, stdin_mode), (stdout, stdout_mode)],
        };
        // keys arrive unbuffered, and as the escape sequences a Unix terminal sends
        let raw_stdin = (stdin_mode
            & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT))
            | ENABLE_VIRTUAL_TERMINAL_INPUT;
        // the console interprets the escape sequences of the sandbox output
        let raw_stdout =
            stdout_mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING | DISABLE_NEWLINE_AUTO_RETURN;
        if unsafe { SetConsoleMode(stdin, raw_stdin) } == 0
            || unsafe { SetConsoleMode(stdout, raw_stdout) } == 0
        {
            return Err("this console does not support virtual terminal sequences".into());
        }
        Ok(guard)
    }
}

#[cfg(windows)]
impl Drop for RawModeGuard {
    fn drop(&mut self) {
        for (handle, mode) in self.saved {
            unsafe { windows_sys::Win32::System::Console::SetConsoleMode(handle, mode) };
        }
    }
}

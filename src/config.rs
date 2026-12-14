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

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::Request;

/// Port files to try, in order: KAIDEN_HOME_DIR, a dev instance started from the
/// current checkout (current directory or any parent), then the packaged app's data directory.
fn port_file_candidates() -> Vec<PathBuf> {
    if let Ok(dir) = std::env::var("KAIDEN_HOME_DIR") {
        return vec![PathBuf::from(dir).join("api-port")];
    }
    // walk up so the dev instance is found from subfolders such as cli/
    let mut candidates: Vec<PathBuf> = std::env::current_dir()
        .map(|cwd| {
            cwd.ancestors()
                .map(|dir| dir.join(".electron-user-data").join("api-port"))
                .collect()
        })
        .unwrap_or_default();
    if let Some(home) = dirs::home_dir() {
        candidates.push(
            home.join(".local")
                .join("share")
                .join("kaiden")
                .join("api-port"),
        );
    }
    candidates
}

/// Local API of a running Kaiden, discovered from its `api-port` file (port, then token).
pub struct Api {
    host: String,
    authorization: String,
}

impl Api {
    pub fn discover() -> Result<Api, Box<dyn Error>> {
        let (port_file, content) = port_file_candidates()
            .into_iter()
            .find_map(|path| {
                fs::read_to_string(&path)
                    .ok()
                    .map(|content| (path, content))
            })
            .ok_or("Kaiden is not running. Start the Kaiden application first.")?;
        let mut lines = content.lines();
        let port: u16 = lines
            .next()
            .and_then(|port| port.trim().parse().ok())
            .ok_or_else(|| format!("Invalid port in {}", port_file.display()))?;
        let token = lines
            .next()
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| format!("Missing token in {}", port_file.display()))?;
        Ok(Api {
            host: format!("127.0.0.1:{port}"),
            authorization: format!("Bearer {token}"),
        })
    }

    fn get_text(&self, path: &str) -> Result<String, Box<dyn Error>> {
        Ok(ureq::get(format!("http://{}{path}", self.host))
            .header("Authorization", &self.authorization)
            .call()
            .map_err(|e| format!("Cannot reach Kaiden. Is the application running? ({e})"))?
            .body_mut()
            .read_to_string()?)
    }

    pub fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, Box<dyn Error>> {
        Ok(serde_json::from_str(&self.get_text(path)?)?)
    }

    pub fn delete(&self, path: &str) -> Result<(), Box<dyn Error>> {
        ureq::delete(format!("http://{}{path}", self.host))
            .header("Authorization", &self.authorization)
            .call()?;
        Ok(())
    }

    pub fn websocket_request(&self, path: &str) -> Result<Request, Box<dyn Error>> {
        let mut request = format!("ws://{}{path}", self.host).into_client_request()?;
        request
            .headers_mut()
            .insert("Authorization", self.authorization.parse()?);
        Ok(request)
    }
}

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
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::Request;

/// Port files to try, in order: only the one of KAIDEN_HOME_DIR when it is set; otherwise a dev
/// instance started from the current checkout (current directory or any parent), then the
/// installed application's data directory.
fn port_file_candidates(
    kaiden_home_dir: Option<&str>,
    current_dir: Option<&Path>,
    home_dir: Option<&Path>,
) -> Vec<PathBuf> {
    if let Some(dir) = kaiden_home_dir {
        return vec![Path::new(dir).join("api-port")];
    }
    // walk up so the dev instance is found from subfolders
    let mut candidates: Vec<PathBuf> = current_dir
        .map(|cwd| {
            cwd.ancestors()
                .map(|dir| dir.join(".electron-user-data").join("api-port"))
                .collect()
        })
        .unwrap_or_default();
    if let Some(home) = home_dir {
        candidates.push(
            home.join(".local")
                .join("share")
                .join("kaiden")
                .join("api-port"),
        );
    }
    candidates
}

/// Local API of a running Kaiden, discovered from its `api-port` file.
pub struct Api {
    host: String,
    authorization: String,
}

impl Api {
    pub fn discover() -> Result<Api, Box<dyn Error>> {
        let kaiden_home_dir = std::env::var("KAIDEN_HOME_DIR").ok();
        let current_dir = std::env::current_dir().ok();
        let home_dir = dirs::home_dir();
        let (port_file, content) = port_file_candidates(
            kaiden_home_dir.as_deref(),
            current_dir.as_deref(),
            home_dir.as_deref(),
        )
        .into_iter()
        .find_map(|path| {
            fs::read_to_string(&path)
                .ok()
                .map(|content| (path, content))
        })
        .ok_or("Kaiden is not running. Start the Kaiden application first.")?;
        Api::parse(&content).map_err(|e| format!("{e} in {}", port_file.display()).into())
    }

    /// Reads the content of an `api-port` file: the port on the first line, the token on the second.
    fn parse(content: &str) -> Result<Api, &'static str> {
        let mut lines = content.lines();
        let port: u16 = lines
            .next()
            .and_then(|port| port.trim().parse().ok())
            .ok_or("Invalid port")?;
        let token = lines
            .next()
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or("Missing token")?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kaiden_home_dir_is_the_only_candidate_when_set() {
        let candidates = port_file_candidates(
            Some("/custom"),
            Some(Path::new("/work/kaiden")),
            Some(Path::new("/home/me")),
        );
        assert_eq!(candidates, vec![Path::new("/custom").join("api-port")]);
    }

    #[test]
    fn candidates_walk_up_from_the_current_directory_then_use_the_home_directory() {
        let candidates = port_file_candidates(
            None,
            Some(Path::new("/work/kaiden")),
            Some(Path::new("/home/me")),
        );
        let dev = |dir: &str| Path::new(dir).join(".electron-user-data").join("api-port");
        assert_eq!(
            candidates,
            vec![
                dev("/work/kaiden"),
                dev("/work"),
                dev("/"),
                Path::new("/home/me")
                    .join(".local")
                    .join("share")
                    .join("kaiden")
                    .join("api-port"),
            ]
        );
    }

    #[test]
    fn no_candidate_without_any_directory() {
        assert!(port_file_candidates(None, None, None).is_empty());
    }

    #[test]
    fn parse_reads_the_port_then_the_token() {
        let api = Api::parse("51220\nsecret\n").expect("valid file");
        assert_eq!(api.host, "127.0.0.1:51220");
        assert_eq!(api.authorization, "Bearer secret");
    }

    #[test]
    fn parse_accepts_windows_line_endings() {
        let api = Api::parse("51220\r\nsecret\r\n").expect("valid file");
        assert_eq!(api.host, "127.0.0.1:51220");
        assert_eq!(api.authorization, "Bearer secret");
    }

    #[test]
    fn parse_rejects_a_port_that_is_not_a_number() {
        assert_eq!(Api::parse("abc\nsecret").err(), Some("Invalid port"));
        assert_eq!(Api::parse("").err(), Some("Invalid port"));
        assert_eq!(Api::parse("70000\nsecret").err(), Some("Invalid port"));
    }

    #[test]
    fn parse_rejects_a_missing_or_blank_token() {
        assert_eq!(Api::parse("51220").err(), Some("Missing token"));
        assert_eq!(Api::parse("51220\n   \n").err(), Some("Missing token"));
    }
}

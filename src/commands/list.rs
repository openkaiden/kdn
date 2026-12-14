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

use comfy_table::{Cell, Table};
use kdn_api_server::{Gateway, Sandbox};

use crate::config::Api;

/// Sandboxes of the given gateway, or of every gateway.
pub fn list_sandboxes(api: &Api, gateway: Option<&str>) -> Result<Vec<Sandbox>, Box<dyn Error>> {
    let gateways = match gateway {
        Some(gateway) => vec![gateway.to_string()],
        None => api
            .get_json::<Vec<Gateway>>("/api/gateways")?
            .into_iter()
            .map(|gateway| gateway.name)
            .collect(),
    };
    let mut sandboxes = Vec::new();
    for gateway in gateways {
        sandboxes
            .extend(api.get_json::<Vec<Sandbox>>(&format!("/api/gateways/{gateway}/sandboxes"))?);
    }
    Ok(sandboxes)
}

/// The gateway of a sandbox: the given one, or the only gateway that has a sandbox with that name.
pub fn resolve_gateway(
    api: &Api,
    name: &str,
    gateway: Option<&str>,
) -> Result<String, Box<dyn Error>> {
    if let Some(gateway) = gateway {
        return Ok(gateway.to_string());
    }
    let gateways: Vec<String> = list_sandboxes(api, None)?
        .into_iter()
        .filter(|sandbox| sandbox.name == name)
        .map(|sandbox| sandbox.gateway)
        .collect();
    match gateways.as_slice() {
        [] => Err(format!("Sandbox \"{name}\" not found").into()),
        [gateway] => Ok(gateway.clone()),
        _ => Err(format!(
            "Sandbox \"{name}\" exists on gateways {}: pick one with --gateway",
            gateways.join(", ")
        )
        .into()),
    }
}

pub fn run(api: &Api, gateway: Option<&str>, json_output: bool) -> Result<(), Box<dyn Error>> {
    let sandboxes = list_sandboxes(api, gateway)?;

    if json_output {
        println!("{}", serde_json::to_string_pretty(&sandboxes)?);
        return Ok(());
    }

    let mut table = Table::new();
    table.set_header(vec!["NAME", "ID", "PHASE", "GATEWAY", "SOURCE"]);
    for sandbox in &sandboxes {
        table.add_row(vec![
            Cell::new(&sandbox.name),
            Cell::new(&sandbox.id[..sandbox.id.len().min(12)]),
            Cell::new(&sandbox.phase),
            Cell::new(&sandbox.gateway),
            Cell::new(sandbox.source_path.as_deref().unwrap_or("")),
        ]);
    }
    println!("{table}");
    Ok(())
}

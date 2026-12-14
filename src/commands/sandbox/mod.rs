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

mod agent;
mod delete;
mod list;
mod terminal;

use std::error::Error;

use clap::Subcommand;

use crate::config::Api;

#[derive(Subcommand)]
pub enum SandboxCommands {
    /// List sandboxes
    #[command(alias = "ls")]
    List {
        /// Output format (json)
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Delete a sandbox
    #[command(alias = "rm")]
    Delete {
        /// Sandbox name
        name: String,
    },
    /// Connect to a sandbox terminal
    Terminal {
        /// Sandbox name
        name: String,
        /// Command to run (default: /bin/sh)
        #[arg(trailing_var_arg = true)]
        command: Vec<String>,
    },
    /// Start an interactive agent session
    Agent {
        /// Sandbox name
        name: String,
    },
}

/// Runs a sandbox command against the running Kaiden.
pub fn run(command: SandboxCommands, gateway: Option<&str>) -> Result<(), Box<dyn Error>> {
    let api = Api::discover()?;
    match command {
        SandboxCommands::List { output } => {
            list::run(&api, gateway, output.as_deref() == Some("json"))
        }
        SandboxCommands::Delete { name } => delete::run(&api, &name, gateway),
        SandboxCommands::Terminal { name, command } => {
            terminal::run(&api, &name, &command, gateway)
        }
        SandboxCommands::Agent { name } => agent::run(&api, &name, gateway),
    }
}

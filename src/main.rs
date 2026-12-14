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

mod commands;
mod config;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "kdn", about = "Manage Kaiden sandboxes")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Sandbox operations
    #[command(alias = "sbx")]
    Sandbox {
        #[command(subcommand)]
        command: SandboxCommands,

        /// Gateway name (optional: list covers every gateway, other commands find the sandbox's gateway)
        #[arg(long, global = true)]
        gateway: Option<String>,
    },
}

#[derive(Subcommand)]
enum SandboxCommands {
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Sandbox { command, gateway } => {
            let api = config::Api::discover()?;
            match command {
                SandboxCommands::List { output } => {
                    let json = output.as_deref() == Some("json");
                    commands::list::run(&api, gateway.as_deref(), json)?;
                }
                SandboxCommands::Delete { name } => {
                    commands::delete::run(&api, &name, gateway.as_deref())?;
                }
                SandboxCommands::Terminal { name, command } => {
                    commands::terminal::run(&api, &name, &command, gateway.as_deref())?;
                }
                SandboxCommands::Agent { name } => {
                    commands::agent::run(&api, &name, gateway.as_deref())?;
                }
            }
        }
    }

    Ok(())
}

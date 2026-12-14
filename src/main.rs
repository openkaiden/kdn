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

use commands::sandbox::SandboxCommands;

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Sandbox { command, gateway } => {
            commands::sandbox::run(command, gateway.as_deref())
        }
    }
}

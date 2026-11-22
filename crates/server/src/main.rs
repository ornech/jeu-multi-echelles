//! The `server` command. S1 provides `enroll`; `run` arrives with S2 (it needs the world).

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "server")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Appends one device to the enrollment file, and does nothing else.
    Enroll {
        #[arg(long)]
        account: String,
        #[arg(long)]
        public_key: String,
        #[arg(long)]
        enrolments: PathBuf,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Enroll {
            account,
            public_key,
            enrolments,
        } => match server::enrollment::append(&enrolments, &account, &public_key) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
    }
}

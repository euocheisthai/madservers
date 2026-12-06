use std::{
    io::{self, IsTerminal},
    process::ExitCode,
};

use anyhow::bail;
use clap::{Parser, Subcommand};
use core::result::Result;

mod scenario;
use scenario::Scenario;

mod list;
use list::list;

mod bootstrap;
use bootstrap::bootstrap;

mod start;
use start::start;

mod hint;
use hint::hint;

mod check;
use check::check;

mod sockets;
use tokio;

mod exc;

#[derive(serde::Serialize, serde::Deserialize)]
struct State {
    scenario: Option<Scenario>,
}
type SharedState = State;

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,

    #[arg(long, value_name = "TASK")]
    exc: Option<u8>,

    #[arg(short, long, action = clap::ArgAction::Count, default_value_t = 1)]
    debug: u8,
}

#[derive(Subcommand)]
enum Command {
    List,
    Bootstrap { scenario_name: String },
    Start { scenario_name: String },
    Check,
    Hint,
    Destroy,
    Reset
}

#[tokio::main]
async fn main() -> Result<ExitCode, anyhow::Error> {
    let args: Args = Args::parse();

    if let Some(task) = args.exc {
        exc::run(task).await?;
        return Ok(ExitCode::SUCCESS);
    }

    match args.debug {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is on"),
        _ => println!("Don't be crazy"),
    }

    let _start_dir: std::path::PathBuf = std::env::current_dir().unwrap();
    let mut app_state: SharedState = State { scenario: None };

    match args.command {
        None => {
            if !io::stdout().is_terminal() {
                bail!("Unsupported or missing terminal/TTY");
            }
        }
        Some(Command::List) => {
            list()?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Bootstrap { scenario_name }) => {
            bootstrap(scenario_name)?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Start { scenario_name }) => {
            start(scenario_name, app_state).await.unwrap();
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Check {}) => {
            check().await.map_err(|e| anyhow::anyhow!("{e}"))?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Hint) => {
            hint().await.map_err(|e| anyhow::anyhow!("{e}"))?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Destroy) => {
            println!("destroy");
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Reset) => {
            println!("reset");
            return Ok(ExitCode::SUCCESS);
        }
    }
    return Ok(ExitCode::SUCCESS);
}

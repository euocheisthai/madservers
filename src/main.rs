use std::sync::Arc;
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

struct State {
    scenarios_base_dir: String,
    scenario: Option<Scenario>,
}
type SharedState = Arc<State>;

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,

    #[arg(short, long, action = clap::ArgAction::Count, default_value_t = 1)]
    debug: u8,
}

#[derive(Subcommand)]
enum Command {
    List,
    Bootstrap { bootstrap_scenario_name: String },
    Start { start_scenario_name: String },
    Destroy,
    Reset,
    Hint,
    Check,
}

fn main() -> Result<ExitCode, anyhow::Error> {
    let args: Args = Args::parse();

    // let scenarios_base_dir: String =
    //     std::env::var("MADSERVERS_SCENARIOS_PATH").unwrap_or("./scenarios".to_string());

    match args.debug {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is on"),
        _ => println!("Don't be crazy"),
    }

    match args.command {
        None => {
            if !io::stdout().is_terminal() {
                bail!("Unsupported or missing terminal/TTY");
            }
        }
        Some(Command::List) => {
            list();
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Bootstrap {
            bootstrap_scenario_name,
        }) => {
            bootstrap(bootstrap_scenario_name)?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Start {
            start_scenario_name,
        }) => {
            println!("start");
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
        Some(Command::Hint) => {
            println!("hint");
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Check) => {
            println!("check");
            return Ok(ExitCode::SUCCESS);
        }
    }
    return Ok(ExitCode::SUCCESS);
}

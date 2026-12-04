use std::path::PathBuf;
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

mod start;
use start::start;

mod check;
use check::check;

struct State {
    start_dir: PathBuf,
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
    Bootstrap { scenario_name: String },
    Start { scenario_name: String },
    Check,
    Destroy,
    Reset,
    Hint,
}

fn main() -> Result<ExitCode, anyhow::Error> {
    let args: Args = Args::parse();

    match args.debug {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is on"),
        _ => println!("Don't be crazy"),
    }

    let start_dir: std::path::PathBuf = std::env::current_dir().unwrap();
    let app_state: SharedState = Arc::new(State {
        start_dir,
        scenario: None,
    });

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
        Some(Command::Bootstrap {
            scenario_name,
        }) => {
            bootstrap(scenario_name)?;
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Start {
            scenario_name,
        }) => {
            start(scenario_name, app_state)?; // loads data to a shared state
            // what does it mean for a scenario to be started?
            // - `app_state` is loaded into memory with `scenario` being set
            // - some watcher is watching for a condition to become true
            // which condition? running `completion_check_path` every ? sec and checking?
            // - scenario is over as soon as this condition == true
            //
            // alternatively, you have to manually run `madservers check` to launch this script
            return Ok(ExitCode::SUCCESS);
        }
        Some(Command::Check{}) => {
            // check(); // some shared state data loaded in start()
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

    }
    return Ok(ExitCode::SUCCESS);
}

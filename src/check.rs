use std::env;
use std::process::Command;
use crate::scenario::Scenario;
use crate::sockets::*;

pub async fn check() -> Result<(), Box<dyn std::error::Error>> {
    // let scenarios_base_dir: String =
    //     env::var("MADSERVERS_SCENARIOS_PATH").unwrap_or("./scenarios".to_string());
    // let checker_script_path: String = scenarios_base_dir + "/" + &scenario.name + &scenario.completion_check_path;
    // println!("checker_script_path: {checker_script_path}");

    let app_state = get_state().await?;
    Ok(())
}

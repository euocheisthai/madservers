use std::env;
use std::process::Command;
use crate::scenario::Scenario;

pub fn check(scenario: Scenario) {
    let scenarios_base_dir: String =
        env::var("MADSERVERS_SCENARIOS_PATH").unwrap_or("./scenarios".to_string());
    let checker_script_path: String = scenarios_base_dir + "/" + &scenario.name + &scenario.completion_check_path;
    println!("checker_script_path: {checker_script_path}");

    // let status = Command::new("mkdir")
    //     .arg("projects")
    //     .status()
    //     .expect("mkdir command should execute successfully");

    // if status.success() {
    //     println!("'projects/' directory created");
    // } else {
    //     println!("failed to create 'projects/' directory: {status}");
    // }
}

use crate::SharedState;
use crate::list::get_scenario_info;
use crate::scenario::Scenario;
use anyhow::Context;

pub fn start(scenario_name: String, app_state: SharedState) -> anyhow::Result<(), anyhow::Error> {
    let scenario: Scenario = get_scenario_info(Some(&scenario_name))?
        .into_iter()
        .next()
        .context("no scenario was returned by the loader")?;

    load_scenario(scenario, app_state);
    // start watcher - watcher();

    // then have the watcher repeatedly call check(scenario);
    Ok(())
}

fn load_scenario(scenario: Scenario, app_state: SharedState) {
    // modify shared state here
}

fn watcher() {
    // for checking shell script logic - something like this
    // let status = Command::new("./check.sh")
    //                      .arg("check")
    //                      .status()
    //                      .expect("some failure msg");

    // match status.code() {
    //     Some(code) => println!("Exited with status code: {}", code), // if 0 its ok, if anything else - nope
    //     None       => println!("Process terminated by signal")
    // }
}

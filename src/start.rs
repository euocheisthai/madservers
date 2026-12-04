use std::process::Command;
use crate::check::check;
use crate::scenario::Scenario;
use serde_yaml;
use std;
use crate::list::get_scenario_info;

// for checking shell script logic - something like this

// let status = Command::new("./check.sh")
//                      .arg("check")
//                      .status()
//                      .expect("some failure msg");

// match status.code() {
//     Some(code) => println!("Exited with status code: {}", code), // if 0 its ok, if anything else - nope
//     None       => println!("Process terminated by signal")
// }

pub fn start(scenario_name: String) {
    // read meta.yaml of this scenario into a Scenario struct
    get_scenario_info(Some(&scenario_name));
    // save it to shared state
    // then have the watcher repeatedly call check(scenario);
}

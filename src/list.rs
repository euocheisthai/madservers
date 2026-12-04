use crate::scenario::Scenario;
use serde_yaml;
use std::{
    env,
    path::{Path},
};

pub fn list() {
    println!("Available scenarios:");
    get_scenario_info(None);
}

pub fn get_scenario_info(scenario_name: Option<&str>) {
    let scenarios_base_dir: String =
        env::var("MADSERVERS_SCENARIOS_PATH").unwrap_or("./scenarios".to_string());
    let paths = std::fs::read_dir(Path::new(&scenarios_base_dir)).unwrap();
    let paths = paths.filter(|path| {
        let binding = path.as_ref().unwrap().path();
        let dir_name = binding.file_name().unwrap();
        match scenario_name {
            Some(name) => dir_name == name,
            None => true,
        }
    });
    for path in paths {
        let meta_yaml = path.unwrap().path().join("meta.yaml");
        let _ = match std::fs::File::open(&meta_yaml) {
            Ok(f) => {
                let data_f: Scenario = serde_yaml::from_reader(f).unwrap();
                println!(
                    "Scenario: {:?}\nDescription: {:?}\nOnly needs a namespace: {:?}",
                    data_f.name.as_str(),
                    data_f.description.as_str(),
                    data_f.namespaced
                );
            }
            Err(e) => {
                eprintln!("can't find meta_yaml in {:?}: {}", meta_yaml, e);
            }
        };
    }
}

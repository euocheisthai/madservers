use crate::scenario::Scenario;
use serde_yaml;
use std::{
    env,
    fs::DirEntry,
    io,
    path::{Path, PathBuf},
};

pub fn list() {
    let scenarios_base_dir: String =
        env::var("MADSERVERS_SCENARIOS_PATH").unwrap_or("./scenarios".to_string());
    let paths = std::fs::read_dir(Path::new(&scenarios_base_dir)).unwrap();
    for path in paths {
        let meta_yaml = path.unwrap().path().join("meta.yaml");
        let _ = match std::fs::File::open(&meta_yaml) {
            Ok(f) => {
                let data_f: Scenario = serde_yaml::from_reader(f).unwrap();
                println!("Scenario: {:?}", data_f.name.as_str());
                println!("Description: {:?}", data_f.description.as_str());
                println!("Only needs a namespace: {:?}", data_f.namespaced);
                println!("---")
            }
            Err(e) => {
                eprintln!("can't find meta_yaml in {:?}: {}", meta_yaml, e);
                println!("---")
            }
        };
    }
}

use crate::scenario::Scenario;
use anyhow::{Context, bail};
use std::{env, fs, path::Path};

pub fn list() -> anyhow::Result<()> {
    let scenarios: Vec<Scenario> = get_scenario_info(None)?;
    println!("Available scenarios:");
    for scenario in scenarios {
        println!(
            "Scenario: {:?}\nDescription: {:?}\nOnly needs a namespace: {:?}",
            scenario.name, scenario.description, scenario.namespaced
        );
    }
    Ok(())
}

// load all scenarios or the one w directory matching scenario_name
pub fn get_scenario_info(scenario_name: Option<&str>) -> anyhow::Result<Vec<Scenario>> {
    let scenarios_base_dir: String =
        env::var("MADSERVERS_SCENARIOS_PATH").unwrap_or("./scenarios".to_string());
    let paths = fs::read_dir(Path::new(&scenarios_base_dir))
        .with_context(|| format!("could not read scenarios directory: {scenarios_base_dir}"))?;
    let mut scenarios = Vec::new();

    for entry in paths {
        let entry = entry.context("could not read a scenario directory entry")?;
        if let Some(name) = scenario_name {
            if entry.file_name() != name {
                continue;
            }
        }
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let meta_yaml = entry.path().join("meta.yaml");
        let file = fs::File::open(&meta_yaml)
            .with_context(|| format!("could not open {}", meta_yaml.display()))?;
        let scenario: Scenario = serde_yaml::from_reader(file)
            .with_context(|| format!("could not parse {}", meta_yaml.display()))?;
        scenarios.push(scenario);
    }

    if let Some(name) = scenario_name {
        if scenarios.is_empty() {
            bail!("scenario '{name}' not found in {scenarios_base_dir}");
        }
    }

    Ok(scenarios)
}

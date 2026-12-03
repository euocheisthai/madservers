use std::path::PathBuf;

//#[derive(Debug)]
pub struct Scenario {
    name: String,
    namespaced: bool,
    templates_dir: PathBuf,
    hints: Vec<String>
}

use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub namespaced: bool,
    pub hints: Vec<String>,
    // manifests live in <scenario>/manifests/
}

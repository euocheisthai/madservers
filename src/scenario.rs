use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use smart_default::SmartDefault;

#[derive(Debug, Serialize, Deserialize, SmartDefault)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub namespaced: bool,
    pub hints: Vec<String>,

    #[default = "check.sh"] #[serde(default = "default_check")]
    pub completion_check_path: String
    // manifests live in <scenario>/manifests/, check in <scenario>/check.sh
}

fn default_check() -> String {
    "check.sh".to_string()
}

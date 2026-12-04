use serde::Deserialize;
use std::path::{Path, PathBuf};
use smart_default::SmartDefault;

#[derive(Debug, Deserialize, SmartDefault)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub namespaced: bool,
    pub hints: Vec<String>,

    #[default = "check.sh"]
    pub completion_check_path: String
    // manifests live in <scenario>/manifests/, check in <scenario>/check.sh
}

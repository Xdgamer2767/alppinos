pub mod install;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstallStatus {
    pub in_progress: bool,
    pub progress: f32,
    pub log: String,
}
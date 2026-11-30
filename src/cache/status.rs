use serde::{Deserialize, Serialize};

/// Last known state of a running or completed shader-cache run.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct CacheStatus {
    pub running: bool,
    pub done: u64,
    pub line: String,
    pub eta_secs: Option<u64>,
    pub last_result: Option<serde_json::Value>,

    #[serde(default)]
    pub pid: u32,
}
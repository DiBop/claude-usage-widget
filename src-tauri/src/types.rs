use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    pub timestamp: String,
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_creation_tokens: u64,
    pub cache_read_tokens: u64,
    pub project: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelUsage {
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectUsage {
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageDay {
    pub date: String,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub cache_creation_tokens: u64,
    pub cache_read_tokens: u64,
    pub cost: f64,
    pub by_model: HashMap<String, ModelUsage>,
    pub by_project: HashMap<String, ProjectUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub project_budgets: HashMap<String, f64>,
    pub project_name_overrides: HashMap<String, String>,
    pub claude_dir: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            project_budgets: HashMap::new(),
            project_name_overrides: HashMap::new(),
            claude_dir: None,
        }
    }
}

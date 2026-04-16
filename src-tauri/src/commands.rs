use crate::types::{UsageDay, Config};
use std::sync::Mutex;
use crate::aggregator::Aggregator;
use std::path::PathBuf;

pub struct AppState {
    pub aggregator: Mutex<Aggregator>,
    pub config: Mutex<Config>,
    pub config_path: PathBuf,
}

#[tauri::command]
pub fn get_usage_today(state: tauri::State<AppState>) -> UsageDay {
    state.aggregator.lock().unwrap().get_today()
}

#[tauri::command]
pub fn get_usage_month(year: i32, month: u32, state: tauri::State<AppState>) -> Vec<UsageDay> {
    state.aggregator.lock().unwrap().get_month(year, month)
}

#[tauri::command]
pub fn get_config(state: tauri::State<AppState>) -> Config {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_config(config: Config, state: tauri::State<AppState>) -> Result<(), String> {
    crate::config::save_config(&config, &state.config_path)?;
    *state.config.lock().unwrap() = config;
    Ok(())
}

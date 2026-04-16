#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod aggregator;
mod commands;
mod config;
mod parser;
mod types;

use aggregator::Aggregator;
use commands::AppState;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use tauri::{Emitter, Manager};

fn build_aggregator(claude_dir: &std::path::Path, config: &types::Config) -> Aggregator {
    let projects_dir = claude_dir.join("projects");
    let Ok(entries) = std::fs::read_dir(&projects_dir) else {
        return Aggregator::new();
    };

    let mut all_records = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() { continue }

        let folder_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let project = parser::derive_project_name(&folder_name, &config.project_name_overrides);

        let Ok(files) = std::fs::read_dir(&path) else { continue };
        for file in files.flatten() {
            let fpath = file.path();
            if fpath.extension().and_then(|e| e.to_str()) != Some("jsonl") { continue }
            if let Ok(records) = parser::parse_session_file(&fpath, &project) {
                all_records.extend(records);
            }
        }
    }

    Aggregator::from_records(all_records)
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let app_handle = app.handle().clone();
            let config_path = app.path().app_data_dir()
                .expect("failed to resolve app data dir")
                .join("config.json");

            let cfg = config::load_config(&config_path);
            let claude_dir = config::resolve_claude_dir(&cfg);
            let aggregator = build_aggregator(&claude_dir, &cfg);

            app.manage(AppState {
                aggregator: Mutex::new(aggregator),
                config: Mutex::new(cfg.clone()),
                config_path,
            });

            let watch_path = claude_dir.join("projects");
            let config_for_watcher = cfg.clone();

            std::thread::spawn(move || {
                let (tx, rx) = mpsc::channel();
                let mut watcher = match RecommendedWatcher::new(tx, notify::Config::default()) {
                    Ok(w) => w,
                    Err(e) => {
                        eprintln!("Failed to create file watcher: {}", e);
                        return;
                    }
                };

                if let Err(e) = watcher.watch(&watch_path, RecursiveMode::Recursive) {
                    eprintln!("Failed to watch {}: {}", watch_path.display(), e);
                    return;
                }

                let mut last_rebuild = std::time::Instant::now();

                for res in rx {
                    let Ok(event) = res else { continue };
                    use notify::EventKind::*;
                    if !matches!(event.kind, Modify(_) | Create(_)) { continue }

                    // Debounce: rebuild at most once per 2 seconds
                    if last_rebuild.elapsed() < Duration::from_secs(2) { continue }
                    last_rebuild = std::time::Instant::now();

                    let claude_dir_inner = config::resolve_claude_dir(&config_for_watcher);
                    let new_agg = build_aggregator(&claude_dir_inner, &config_for_watcher);
                    let state = app_handle.state::<AppState>();
                    *state.aggregator.lock().unwrap() = new_agg;
                    app_handle.emit("usage-updated", ()).ok();
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_usage_today,
            commands::get_usage_month,
            commands::get_config,
            commands::set_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

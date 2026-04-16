mod aggregator;
mod commands;
mod config;
mod parser;
mod types;

use commands::AppState;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use tauri::{Emitter, Manager};

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_handle = app.handle().clone();
            let config_path = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir")
                .join("config.json");

            let cfg = config::load_config(&config_path);
            let claude_dir = config::resolve_claude_dir(&cfg);
            let aggregator = aggregator::build_aggregator(&claude_dir, &cfg);

            app.manage(AppState {
                aggregator: Mutex::new(aggregator),
                config: Mutex::new(cfg),
                config_path,
            });

            let initial_watch_path = claude_dir.join("projects");

            std::thread::spawn(move || {
                let (tx, rx) = mpsc::channel();
                let mut watcher = match RecommendedWatcher::new(tx, notify::Config::default()) {
                    Ok(w) => w,
                    Err(e) => {
                        eprintln!("Failed to create file watcher: {}", e);
                        return;
                    }
                };

                if let Err(e) = watcher.watch(&initial_watch_path, RecursiveMode::Recursive) {
                    eprintln!("Failed to watch {}: {}", initial_watch_path.display(), e);
                    return;
                }

                let mut current_watch_path = initial_watch_path;
                let mut last_rebuild = std::time::Instant::now();

                for res in rx {
                    let Ok(event) = res else { continue };
                    use notify::EventKind::*;
                    if !matches!(event.kind, Modify(_) | Create(_)) {
                        continue;
                    }

                    if last_rebuild.elapsed() < Duration::from_secs(2) {
                        continue;
                    }
                    last_rebuild = std::time::Instant::now();

                    let config_snapshot = {
                        let state = app_handle.state::<AppState>();
                        let x = state.config.lock().unwrap_or_else(|e| e.into_inner()).clone(); x
                    };

                    let new_claude_dir = config::resolve_claude_dir(&config_snapshot);
                    let new_watch_path = new_claude_dir.join("projects");

                    if new_watch_path != current_watch_path {
                        let _ = watcher.unwatch(&current_watch_path);
                        if let Err(e) = watcher.watch(&new_watch_path, RecursiveMode::Recursive) {
                            eprintln!("Failed to watch {}: {}", new_watch_path.display(), e);
                        } else {
                            current_watch_path = new_watch_path;
                        }
                    }

                    let new_agg = aggregator::build_aggregator(&new_claude_dir, &config_snapshot);

                    {
                        let state = app_handle.state::<AppState>();
                        match state.aggregator.lock() {
                            Ok(mut agg) => *agg = new_agg,
                            Err(e) => *e.into_inner() = new_agg,
                        };
                    }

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

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod types;
mod parser;
mod aggregator;
mod config;

fn main() {
    claude_usage_widget_lib::run()
}

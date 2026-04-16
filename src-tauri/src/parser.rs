use std::path::{Path, PathBuf};
use std::collections::HashMap;
use serde::Deserialize;
use crate::types::UsageRecord;

#[derive(Deserialize)]
struct RawUsage {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cache_creation_input_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct RawMessage {
    model: Option<String>,
    usage: Option<RawUsage>,
}

#[derive(Deserialize)]
struct RawLine {
    #[serde(rename = "type")]
    kind: Option<String>,
    timestamp: Option<String>,
    message: Option<RawMessage>,
}

pub fn parse_session_file(path: &Path, project: &str) -> Result<Vec<UsageRecord>, String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut records = Vec::new();

    for line in content.lines() {
        let Ok(raw) = serde_json::from_str::<RawLine>(line) else { continue };
        if raw.kind.as_deref() != Some("assistant") { continue }

        let Some(msg) = raw.message else { continue };
        let Some(model) = msg.model else { continue };
        let Some(usage) = msg.usage else { continue };
        let Some(timestamp) = raw.timestamp else { continue };

        records.push(UsageRecord {
            timestamp,
            model,
            input_tokens: usage.input_tokens.unwrap_or(0),
            output_tokens: usage.output_tokens.unwrap_or(0),
            cache_creation_tokens: usage.cache_creation_input_tokens.unwrap_or(0),
            cache_read_tokens: usage.cache_read_input_tokens.unwrap_or(0),
            project: project.to_string(),
        });
    }

    Ok(records)
}

/// Derives a display name from a Claude project folder name.
/// Folder names encode the working directory path with '/' replaced by '-' and a leading '-'.
/// Uses greedy path matching to handle project names that contain hyphens.
pub fn derive_project_name(folder_name: &str, overrides: &HashMap<String, String>) -> String {
    if let Some(name) = overrides.get(folder_name) {
        return name.clone();
    }

    // Strip the leading '-' to get the encoded path
    let encoded = folder_name.strip_prefix('-').unwrap_or(folder_name);

    if let Some(home) = dirs::home_dir() {
        if let Some(resolved) = greedy_path_match(encoded, &home) {
            // If we resolved to the home dir itself, label it "(home)"
            if resolved == home {
                return "(home)".to_string();
            }
            let basename = resolved
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(folder_name);
            return basename.to_string();
        }
    }

    folder_name.to_string()
}

/// Greedily reconstruct the real path by trying the longest possible
/// next directory segment at each step. Handles hyphens in directory names.
fn greedy_path_match(encoded: &str, _home: &Path) -> Option<PathBuf> {
    let parts: Vec<&str> = encoded.split('-').collect();
    let mut current = PathBuf::from("/");
    let mut i = 0;

    while i < parts.len() {
        let mut found = false;
        // Try longest possible segment first (rightmost split point)
        for j in (i..parts.len()).rev() {
            let segment = parts[i..=j].join("-");
            let candidate = current.join(&segment);
            if candidate.exists() {
                current = candidate;
                i = j + 1;
                found = true;
                break;
            }
        }
        if !found {
            return None;
        }
    }

    Some(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_assistant_message() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"type":"assistant","timestamp":"2026-04-16T10:00:00.000Z","message":{{"model":"claude-sonnet-4-6","usage":{{"input_tokens":100,"output_tokens":50,"cache_creation_input_tokens":200,"cache_read_input_tokens":300}}}}}}"#).unwrap();

        let records = parse_session_file(file.path(), "voice-assistant").unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].input_tokens, 100);
        assert_eq!(records[0].output_tokens, 50);
        assert_eq!(records[0].cache_creation_tokens, 200);
        assert_eq!(records[0].cache_read_tokens, 300);
        assert_eq!(records[0].model, "claude-sonnet-4-6");
        assert_eq!(records[0].project, "voice-assistant");
        assert_eq!(records[0].timestamp, "2026-04-16T10:00:00.000Z");
    }

    #[test]
    fn test_skips_non_assistant_lines() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"type":"user","message":{{"role":"user","content":"hello"}}}}"#).unwrap();
        writeln!(file, r#"{{"type":"assistant","timestamp":"2026-04-16T10:00:01.000Z","message":{{"model":"claude-sonnet-4-6","usage":{{"input_tokens":10,"output_tokens":5,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}}}}"#).unwrap();

        let records = parse_session_file(file.path(), "test").unwrap();
        assert_eq!(records.len(), 1);
    }

    #[test]
    fn test_skips_malformed_lines() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "not json at all").unwrap();
        writeln!(file, r#"{{"type":"assistant","timestamp":"2026-04-16T10:00:01.000Z","message":{{"model":"claude-haiku-4-5","usage":{{"input_tokens":5,"output_tokens":2,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}}}}"#).unwrap();

        let records = parse_session_file(file.path(), "test").unwrap();
        assert_eq!(records.len(), 1);
    }

    #[test]
    fn test_derive_project_name_simple() {
        let overrides = std::collections::HashMap::new();
        let name = derive_project_name("-home-steven-projects-kexp-player", &overrides);
        assert_eq!(name, "kexp-player");
    }

    #[test]
    fn test_derive_project_name_with_override() {
        let mut overrides = std::collections::HashMap::new();
        overrides.insert("-home-steven-projects-voice-assistant".to_string(), "ESP32 Assistant".to_string());
        let name = derive_project_name("-home-steven-projects-voice-assistant", &overrides);
        assert_eq!(name, "ESP32 Assistant");
    }

    #[test]
    fn test_derive_project_name_home() {
        let overrides = std::collections::HashMap::new();
        let name = derive_project_name("-home-steven", &overrides);
        assert_eq!(name, "(home)");
    }
}

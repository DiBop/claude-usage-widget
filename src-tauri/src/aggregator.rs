use std::collections::HashMap;
use crate::types::{UsageRecord, UsageDay};
use chrono::Datelike; // provides .year() and .month() on DateTime

pub struct ModelPricing {
    pub input_per_mtok: f64,
    pub output_per_mtok: f64,
    pub cache_write_per_mtok: f64,
    pub cache_read_per_mtok: f64,
}

pub fn get_pricing(model: &str) -> ModelPricing {
    // Prices in $/MTok as of 2026-04. Update here when Anthropic changes pricing.
    if model.contains("opus") {
        ModelPricing {
            input_per_mtok: 15.0,
            output_per_mtok: 75.0,
            cache_write_per_mtok: 18.75,
            cache_read_per_mtok: 1.50,
        }
    } else if model.contains("haiku") {
        ModelPricing {
            input_per_mtok: 0.80,
            output_per_mtok: 4.0,
            cache_write_per_mtok: 1.0,
            cache_read_per_mtok: 0.08,
        }
    } else {
        // Default: Sonnet pricing
        ModelPricing {
            input_per_mtok: 3.0,
            output_per_mtok: 15.0,
            cache_write_per_mtok: 3.75,
            cache_read_per_mtok: 0.30,
        }
    }
}

pub fn calculate_cost(
    input: u64,
    output: u64,
    cache_write: u64,
    cache_read: u64,
    pricing: &ModelPricing,
) -> f64 {
    (input as f64 / 1_000_000.0) * pricing.input_per_mtok
        + (output as f64 / 1_000_000.0) * pricing.output_per_mtok
        + (cache_write as f64 / 1_000_000.0) * pricing.cache_write_per_mtok
        + (cache_read as f64 / 1_000_000.0) * pricing.cache_read_per_mtok
}

pub struct Aggregator {
    days: HashMap<String, UsageDay>,
}

impl Aggregator {
    pub fn new() -> Self {
        Self { days: HashMap::new() }
    }

    pub fn from_records(records: Vec<UsageRecord>) -> Self {
        let mut agg = Self::new();
        agg.add_records(records);
        agg
    }

    pub fn add_records(&mut self, records: Vec<UsageRecord>) {
        for rec in records {
            let date = rec.timestamp.get(..10).unwrap_or("0000-00-00");
            let day = self.days.entry(date.to_string()).or_default();

            let pricing = get_pricing(&rec.model);
            let cost = calculate_cost(
                rec.input_tokens,
                rec.output_tokens,
                rec.cache_creation_tokens,
                rec.cache_read_tokens,
                &pricing,
            );

            day.date = date.to_string();
            day.tokens_in += rec.input_tokens;
            day.tokens_out += rec.output_tokens;
            day.cache_creation_tokens += rec.cache_creation_tokens;
            day.cache_read_tokens += rec.cache_read_tokens;
            day.cost += cost;

            let model_entry = day.by_model.entry(rec.model.clone()).or_default();
            model_entry.tokens_in += rec.input_tokens;
            model_entry.tokens_out += rec.output_tokens;
            model_entry.cost += cost;

            let project_entry = day.by_project.entry(rec.project.clone()).or_default();
            project_entry.tokens_in += rec.input_tokens;
            project_entry.tokens_out += rec.output_tokens;
            project_entry.cost += cost;
        }
    }

    pub fn get_day(&self, date: &str) -> UsageDay {
        self.days.get(date).cloned().unwrap_or_default()
    }

    pub fn get_month(&self, year: i32, month: u32) -> Vec<UsageDay> {
        let prefix = format!("{:04}-{:02}", year, month);
        let mut days: Vec<UsageDay> = self.days
            .values()
            .filter(|d| d.date.starts_with(&prefix))
            .cloned()
            .collect();
        days.sort_by(|a, b| a.date.cmp(&b.date));
        days
    }

    pub fn get_today(&self) -> UsageDay {
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        self.get_day(&today)
    }

    pub fn get_current_month(&self) -> Vec<UsageDay> {
        let now = chrono::Utc::now();
        self.get_month(now.year(), now.month())
    }
}

impl Default for Aggregator {
    fn default() -> Self {
        Self::new()
    }
}

pub fn build_aggregator(claude_dir: &std::path::Path, config: &crate::types::Config) -> Aggregator {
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

        let project = crate::parser::derive_project_name(&folder_name, &config.project_name_overrides);

        let Ok(files) = std::fs::read_dir(&path) else { continue };
        for file in files.flatten() {
            let fpath = file.path();
            if fpath.extension().and_then(|e| e.to_str()) != Some("jsonl") { continue }
            if let Ok(records) = crate::parser::parse_session_file(&fpath, &project) {
                all_records.extend(records);
            }
        }
    }

    Aggregator::from_records(all_records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_cost_sonnet_input() {
        let pricing = get_pricing("claude-sonnet-4-6");
        // 1M input tokens at $3/MTok = $3.00
        let cost = calculate_cost(1_000_000, 0, 0, 0, &pricing);
        assert!((cost - 3.0).abs() < 0.001, "got {}", cost);
    }

    #[test]
    fn test_calculate_cost_sonnet_output() {
        let pricing = get_pricing("claude-sonnet-4-6");
        // 1M output tokens at $15/MTok = $15.00
        let cost = calculate_cost(0, 1_000_000, 0, 0, &pricing);
        assert!((cost - 15.0).abs() < 0.001, "got {}", cost);
    }

    #[test]
    fn test_calculate_cost_cache_read_cheaper() {
        let pricing = get_pricing("claude-sonnet-4-6");
        let cache_read_cost = calculate_cost(0, 0, 0, 1_000_000, &pricing);
        let input_cost = calculate_cost(1_000_000, 0, 0, 0, &pricing);
        assert!(cache_read_cost < input_cost, "cache read should be cheaper than input");
    }

    #[test]
    fn test_unknown_model_falls_back_to_sonnet() {
        let pricing = get_pricing("claude-unknown-model");
        let cost = calculate_cost(1_000_000, 0, 0, 0, &pricing);
        assert!(cost > 0.0);
    }

    fn make_record(date_time: &str, model: &str, project: &str, input: u64, output: u64) -> UsageRecord {
        UsageRecord {
            timestamp: format!("{}T10:00:00.000Z", date_time),
            model: model.to_string(),
            project: project.to_string(),
            input_tokens: input,
            output_tokens: output,
            cache_creation_tokens: 0,
            cache_read_tokens: 0,
        }
    }

    #[test]
    fn test_daily_token_rollup() {
        let records = vec![
            make_record("2026-04-16", "claude-sonnet-4-6", "voice-assistant", 1000, 200),
            make_record("2026-04-16", "claude-sonnet-4-6", "voice-assistant", 500, 100),
        ];
        let agg = Aggregator::from_records(records);
        let day = agg.get_day("2026-04-16");
        assert_eq!(day.tokens_in, 1500);
        assert_eq!(day.tokens_out, 300);
        assert!(day.cost > 0.0);
    }

    #[test]
    fn test_by_project_rollup() {
        let records = vec![
            make_record("2026-04-16", "claude-sonnet-4-6", "voice-assistant", 1000, 0),
            make_record("2026-04-16", "claude-sonnet-4-6", "kexp-player", 500, 0),
        ];
        let agg = Aggregator::from_records(records);
        let day = agg.get_day("2026-04-16");
        assert!(day.by_project.contains_key("voice-assistant"));
        assert!(day.by_project.contains_key("kexp-player"));
        assert_eq!(day.by_project["voice-assistant"].tokens_in, 1000);
        assert_eq!(day.by_project["kexp-player"].tokens_in, 500);
    }

    #[test]
    fn test_get_month_returns_correct_days() {
        let records = vec![
            make_record("2026-04-15", "claude-sonnet-4-6", "p", 100, 10),
            make_record("2026-04-16", "claude-sonnet-4-6", "p", 200, 20),
            make_record("2026-03-31", "claude-sonnet-4-6", "p", 50, 5),
        ];
        let agg = Aggregator::from_records(records);
        let april = agg.get_month(2026, 4);
        assert_eq!(april.len(), 2);
        assert!(april.iter().all(|d| d.date.starts_with("2026-04")));
    }

    #[test]
    fn test_empty_day_returns_default() {
        let agg = Aggregator::from_records(vec![]);
        let day = agg.get_day("2026-04-16");
        assert_eq!(day.tokens_in, 0);
        assert_eq!(day.cost, 0.0);
    }
}

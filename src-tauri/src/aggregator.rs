use std::collections::HashMap;
use crate::types::{UsageRecord, UsageDay};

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

#[allow(dead_code)]
pub struct Aggregator {
    days: HashMap<String, UsageDay>,
}

impl Aggregator {
    #[allow(dead_code)]
    pub fn new() -> Self { unimplemented!() }
    #[allow(dead_code)]
    pub fn from_records(_records: Vec<UsageRecord>) -> Self { unimplemented!() }
    #[allow(dead_code)]
    pub fn add_records(&mut self, _records: Vec<UsageRecord>) { unimplemented!() }
    #[allow(dead_code)]
    pub fn get_day(&self, _date: &str) -> UsageDay { unimplemented!() }
    #[allow(dead_code)]
    pub fn get_month(&self, _year: i32, _month: u32) -> Vec<UsageDay> { unimplemented!() }
    #[allow(dead_code)]
    pub fn get_today(&self) -> UsageDay { unimplemented!() }
    #[allow(dead_code)]
    pub fn get_current_month(&self) -> Vec<UsageDay> { unimplemented!() }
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
}

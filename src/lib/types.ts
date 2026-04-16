export interface ModelUsage {
  tokens_in: number;
  tokens_out: number;
  cost: number;
}

export interface ProjectUsage {
  tokens_in: number;
  tokens_out: number;
  cost: number;
}

export interface UsageDay {
  date: string;
  tokens_in: number;
  tokens_out: number;
  cache_creation_tokens: number;
  cache_read_tokens: number;
  cost: number;
  by_model: Record<string, ModelUsage>;
  by_project: Record<string, ProjectUsage>;
}

export interface Config {
  project_budgets: Record<string, number>;
  project_name_overrides: Record<string, string>;
  claude_dir: string | null;
}

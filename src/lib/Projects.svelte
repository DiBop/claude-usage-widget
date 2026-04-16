<script lang="ts">
  import type { UsageDay, Config } from './types';

  export let monthDays: UsageDay[];
  export let config: Config;

  interface ProjectSummary {
    name: string;
    cost: number;
    budget: number | null;
  }

  $: projects = (() => {
    const costMap = new Map<string, number>();
    for (const day of monthDays) {
      for (const [name, usage] of Object.entries(day.by_project)) {
        costMap.set(name, (costMap.get(name) ?? 0) + usage.cost);
      }
    }
    const result: ProjectSummary[] = [];
    for (const [name, cost] of costMap.entries()) {
      result.push({ name, cost, budget: config.project_budgets[name] ?? null });
    }
    result.sort((a, b) => b.cost - a.cost);
    return result;
  })();
</script>

{#if projects.length > 0}
<div class="projects-section">
  <div class="label section-label">Projects — This Month</div>
  {#each projects as p}
    {@const pct = p.budget ? Math.min(p.cost / p.budget, 1) : null}
    {@const over = p.budget ? p.cost > p.budget : false}
    <div class="project-card" class:over>
      <div class="project-header">
        <span class="project-name">{p.name}</span>
        <span class="project-cost">
          ${p.cost.toFixed(2)}{p.budget ? ` / $${p.budget.toFixed(2)}` : ''}
        </span>
      </div>
      {#if p.budget}
        <div class="progress-track">
          <div class="progress-fill" class:over style:width="{Math.min(pct! * 100, 100)}%"></div>
        </div>
        <div class="project-footer">
          {#if over}
            <span class="warn">⚠ Over budget by ${(p.cost - p.budget).toFixed(2)}</span>
          {:else}
            <span class="dim">{Math.round(pct! * 100)}% used</span>
            <span class="remaining">${(p.budget - p.cost).toFixed(2)} remaining</span>
          {/if}
        </div>
      {:else}
        <div class="progress-track">
          <div class="progress-fill no-budget" style:width="4px"></div>
        </div>
        <div class="project-footer">
          <span class="dim set-budget">set budget in settings</span>
        </div>
      {/if}
    </div>
  {/each}
</div>
{/if}

<style>
  .projects-section { padding: 4px 14px 12px; }
  .section-label { margin-bottom: 8px; }
  .project-card {
    background: #13151f;
    border: 1px solid #1e2133;
    border-radius: 6px;
    padding: 10px 12px;
    margin-bottom: 6px;
  }
  .project-card.over {
    background: #1f1510;
    border-color: #3a2010;
  }
  .project-header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 6px;
  }
  .project-name { color: #c9d1ff; font-weight: 500; }
  .project-card.over .project-name { color: #ffb86c; }
  .project-cost { color: #555; font-size: 11px; }
  .progress-track {
    background: #1a1d2e;
    border-radius: 3px;
    height: 5px;
    margin-bottom: 4px;
    overflow: hidden;
  }
  .progress-fill {
    background: #7c83ff;
    height: 100%;
    border-radius: 3px;
    transition: width 0.3s ease;
  }
  .progress-fill.over { background: #f0704a; }
  .progress-fill.no-budget { background: #333; }
  .project-footer {
    display: flex;
    justify-content: space-between;
    font-size: 10px;
  }
  .dim { color: #444; }
  .remaining { color: #60c08a; }
  .warn { color: #f0704a; }
  .set-budget { font-style: italic; }
</style>

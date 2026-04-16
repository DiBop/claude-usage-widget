<script lang="ts">
  import type { UsageDay } from './types';

  export let monthDays: UsageDay[];

  interface ModelSummary { name: string; cost: number; pct: number; }

  $: models = (() => {
    const map = new Map<string, number>();
    for (const day of monthDays) {
      for (const [name, usage] of Object.entries(day.by_model)) {
        map.set(name, (map.get(name) ?? 0) + usage.cost);
      }
    }
    const total = [...map.values()].reduce((a, b) => a + b, 0);
    return [...map.entries()]
      .map(([name, cost]): ModelSummary => ({ name, cost, pct: total > 0 ? cost / total : 0 }))
      .sort((a, b) => b.cost - a.cost);
  })();

  const MODEL_COLORS: Record<string, string> = {
    opus: '#f0c060',
    haiku: '#60c08a',
  };

  function modelColor(name: string): string {
    for (const [key, color] of Object.entries(MODEL_COLORS)) {
      if (name.includes(key)) return color;
    }
    return '#7c83ff';
  }

  function shortName(name: string): string {
    return name.replace('claude-', '').replace(/-\d{8}$/, '');
  }
</script>

{#if models.length > 0}
<div class="model-section">
  <div class="label section-label">By Model — This Month</div>
  {#each models as m}
    <div class="model-row">
      <span class="model-name">{shortName(m.name)}</span>
      <div class="bar-track">
        <div class="bar-fill" style:width="{m.pct * 100}%" style:background={modelColor(m.name)}></div>
      </div>
      <span class="model-cost">${m.cost.toFixed(2)}</span>
    </div>
  {/each}
</div>
{/if}

<style>
  .model-section { padding: 0 14px 12px; }
  .section-label { margin-bottom: 8px; }
  .model-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 5px;
  }
  .model-name { font-size: 11px; color: #888; width: 130px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .bar-track { flex: 1; background: #1a1d2e; border-radius: 2px; height: 5px; }
  .bar-fill { height: 100%; border-radius: 2px; transition: width 0.3s ease; }
  .model-cost { font-size: 11px; color: #666; width: 40px; text-align: right; }
</style>

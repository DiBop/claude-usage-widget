<script lang="ts">
  import type { UsageDay } from './types';

  export let today: UsageDay;
  export let monthDays: UsageDay[];

  $: monthCost = monthDays.reduce((sum, d) => sum + d.cost, 0);

  function fmtTokens(n: number): string {
    if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
    if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
    return String(n);
  }

  function fmtCost(n: number): string {
    return `$${n.toFixed(2)}`;
  }
</script>

<div class="stats-bar">
  <div class="tile">
    <div class="label">Today Tokens</div>
    <div class="value purple">{fmtTokens(today.tokens_in + today.tokens_out)}</div>
  </div>
  <div class="tile border-x">
    <div class="label">Today Cost</div>
    <div class="value gold">{fmtCost(today.cost)}</div>
  </div>
  <div class="tile">
    <div class="label">Month Cost</div>
    <div class="value green">{fmtCost(monthCost)}</div>
  </div>
</div>

<style>
  .stats-bar {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    border-bottom: 1px solid #1a1d2e;
  }
  .tile {
    padding: 14px 12px;
    text-align: center;
  }
  .border-x {
    border-left: 1px solid #1a1d2e;
    border-right: 1px solid #1a1d2e;
  }
  .value {
    font-size: 20px;
    font-weight: 700;
    margin-top: 4px;
  }
  .purple { color: #7c83ff; }
  .gold   { color: #f0c060; }
  .green  { color: #60c08a; }
</style>

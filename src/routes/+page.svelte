<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import type { UsageDay, Config } from '$lib/types';
  import StatsBar from '$lib/StatsBar.svelte';
  import MonthChart from '$lib/MonthChart.svelte';
  import Projects from '$lib/Projects.svelte';
  import ModelBar from '$lib/ModelBar.svelte';
  import Settings from '$lib/Settings.svelte';

  let today: UsageDay | null = null;
  let monthDays: UsageDay[] = [];
  let config: Config | null = null;
  let showSettings = false;
  let lastUpdated = '';

  $: knownProjects = [...new Set(monthDays.flatMap(d => Object.keys(d.by_project)))];

  async function loadData() {
    const now = new Date();
    [today, monthDays, config] = await Promise.all([
      invoke<UsageDay>('get_usage_today'),
      invoke<UsageDay[]>('get_usage_month', { year: now.getFullYear(), month: now.getMonth() + 1 }),
      invoke<Config>('get_config'),
    ]);
    lastUpdated = new Date().toLocaleTimeString();
  }

  onMount(async () => {
    await loadData();
    await listen('usage-updated', loadData);
  });
</script>

<div class="app">
  {#if today && config}
    <StatsBar {today} {monthDays} />
    <MonthChart {monthDays} />
    <Projects {monthDays} {config} />
    <ModelBar {monthDays} />
    <footer>
      <span class="status-dot" class:active={!!lastUpdated}></span>
      <span class="label">Updated {lastUpdated || '...'}</span>
      <button class="settings-btn" on:click={() => showSettings = true}>⚙</button>
    </footer>
  {:else}
    <div class="loading">Loading...</div>
  {/if}

  {#if showSettings && config}
    <Settings {config} {knownProjects} on:close={() => showSettings = false} on:saved={loadData} />
  {/if}
</div>

<style>
  .app { display: flex; flex-direction: column; min-height: 100vh; }
  footer {
    border-top: 1px solid #1a1d2e;
    padding: 8px 14px;
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: auto;
  }
  .status-dot { width: 6px; height: 6px; border-radius: 50%; background: #333; }
  .status-dot.active { background: #60c08a; }
  .settings-btn { margin-left: auto; background: none; border: none; color: #444; cursor: pointer; font-size: 14px; padding: 2px 4px; }
  .settings-btn:hover { color: #888; }
  .loading { display: flex; align-items: center; justify-content: center; height: 200px; color: #444; }
</style>

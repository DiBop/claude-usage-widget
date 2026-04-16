<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import type { Config } from './types';

  export let config: Config;
  export let knownProjects: string[] = [];

  const dispatch = createEventDispatcher();

  // Merge known projects with already-budgeted ones
  $: allProjects = [...new Set([...knownProjects, ...Object.keys(config.project_budgets)])];

  let budgets: Record<string, number | ''> = {};
  $: {
    budgets = Object.fromEntries(
      allProjects.map(p => [p, config.project_budgets[p] ?? ''])
    );
  }

  $: claudeDir = config.claude_dir ?? '';
  let overrides: Record<string, string> = {};
  $: {
    overrides = Object.fromEntries(
      allProjects.map(p => [p, config.project_name_overrides[p] ?? ''])
    );
  }
  let saving = false;
  let error = '';

  async function save() {
    saving = true;
    error = '';
    try {
      const updated: Config = {
        project_budgets: Object.fromEntries(
          Object.entries(budgets)
            .filter(([, v]) => v !== '' && !isNaN(Number(v)))
            .map(([k, v]) => [k, Number(v)])
        ),
        project_name_overrides: Object.fromEntries(
          Object.entries(overrides).filter(([, v]) => v.trim() !== '')
        ),
        claude_dir: claudeDir || null,
      };
      await invoke('set_config', { config: updated });
      dispatch('saved');
      dispatch('close');
    } catch (e: any) {
      error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<div class="overlay" on:click|self={() => dispatch('close')} role="presentation">
  <div class="panel">
    <div class="panel-header">
      <h2>Settings</h2>
      <button class="close-btn" on:click={() => dispatch('close')}>✕</button>
    </div>

    <div class="section">
      <div class="label">Monthly budgets ($)</div>
      <p class="hint">Set a monthly spending budget per project.</p>
      {#each allProjects as project}
        <div class="budget-row">
          <span class="budget-label">{project}</span>
          <input type="number" min="0" step="0.5" bind:value={budgets[project]} />
        </div>
      {/each}
      {#if allProjects.length === 0}
        <p class="hint">No projects found yet. Use Claude Code in a project to see it here.</p>
      {/if}
    </div>

    <div class="section">
      <div class="label">Project name overrides</div>
      <p class="hint">Override the display name for a project folder.</p>
      {#each allProjects as project}
        <div class="budget-row">
          <span class="budget-label">{project}</span>
          <input type="text" class="name-input" placeholder="display name" bind:value={overrides[project]} />
        </div>
      {/each}
    </div>

    <div class="section">
      <div class="label">Claude data directory</div>
      <input class="full-input" type="text" placeholder="Default: ~/.claude" bind:value={claudeDir} />
    </div>

    {#if error}
      <div class="error">{error}</div>
    {/if}

    <div class="actions">
      <button class="cancel-btn" on:click={() => dispatch('close')}>Cancel</button>
      <button class="save-btn" on:click={save} disabled={saving}>
        {saving ? 'Saving...' : 'Save'}
      </button>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed; inset: 0;
    background: rgba(0,0,0,0.6);
    display: flex; justify-content: flex-end;
    z-index: 100;
  }
  .panel {
    background: #13151f;
    border-left: 1px solid #1e2133;
    width: 280px;
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: 16px;
    overflow-y: auto;
  }
  .panel-header {
    display: flex; justify-content: space-between; align-items: center;
    margin-bottom: 16px;
  }
  .close-btn { background: none; border: none; color: #555; cursor: pointer; font-size: 16px; }
  .section { margin-bottom: 16px; }
  .hint { font-size: 11px; color: #444; margin: 4px 0 8px; }
  .budget-row { display: flex; align-items: center; gap: 8px; margin-bottom: 6px; }
  .budget-label { flex: 1; font-size: 12px; color: #888; }
  input[type="number"] { width: 70px; background: #1a1d2e; border: 1px solid #2a2d3e; border-radius: 4px; color: #c9d1ff; padding: 4px 8px; font-size: 12px; }
  .name-input { width: 100px; background: #1a1d2e; border: 1px solid #2a2d3e; border-radius: 4px; color: #c9d1ff; padding: 4px 8px; font-size: 12px; }
  .full-input { width: 100%; background: #1a1d2e; border: 1px solid #2a2d3e; border-radius: 4px; color: #c9d1ff; padding: 6px 8px; font-size: 12px; }
  .actions { display: flex; gap: 8px; margin-top: auto; padding-top: 16px; }
  .cancel-btn { flex: 1; padding: 8px; background: #1a1d2e; border: 1px solid #2a2d3e; border-radius: 4px; color: #888; cursor: pointer; }
  .save-btn { flex: 1; padding: 8px; background: #7c83ff; border: none; border-radius: 4px; color: #fff; cursor: pointer; font-weight: 600; }
  .save-btn:disabled { opacity: 0.5; cursor: default; }
  .error { color: #f0704a; font-size: 11px; margin-bottom: 8px; }
</style>

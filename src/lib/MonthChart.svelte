<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import {
    Chart, BarController, BarElement,
    CategoryScale, LinearScale, Tooltip
  } from 'chart.js';
  import type { UsageDay } from './types';

  Chart.register(BarController, BarElement, CategoryScale, LinearScale, Tooltip);

  export let monthDays: UsageDay[];

  let canvas: HTMLCanvasElement;
  let chart: Chart | null = null;

  function buildChartData(days: UsageDay[]) {
    const now = new Date();
    const year = now.getFullYear();
    const month = now.getMonth(); // 0-indexed
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    const today = now.getDate();

    const labels: string[] = [];
    const data: number[] = [];
    const colors: string[] = [];

    const dayMap = new Map(days.map(d => [d.date, d.cost]));

    for (let d = 1; d <= daysInMonth; d++) {
      const dateStr = `${year}-${String(month + 1).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
      labels.push(d === today ? 'today' : String(d));
      data.push(dayMap.get(dateStr) ?? 0);
      colors.push(d === today ? '#7c83ff' : d < today ? '#2a2d3e' : '#1a1d2e');
    }

    return { labels, data, colors };
  }

  onMount(() => {
    const { labels, data, colors } = buildChartData(monthDays);
    chart = new Chart(canvas, {
      type: 'bar',
      data: {
        labels,
        datasets: [{
          data,
          backgroundColor: colors,
          borderRadius: 2,
          borderSkipped: false,
        }]
      },
      options: {
        responsive: true,
        maintainAspectRatio: false,
        plugins: { legend: { display: false }, tooltip: { callbacks: {
          label: (ctx) => ` $${(ctx.raw as number).toFixed(3)}`
        }}},
        scales: {
          x: { grid: { display: false }, ticks: { color: '#444', font: { size: 9 }, maxRotation: 0, autoSkip: true, maxTicksLimit: 5 } },
          y: { display: false, grid: { display: false } }
        }
      }
    });
  });

  onDestroy(() => chart?.destroy());

  $: if (chart) {
    const { labels, data, colors } = buildChartData(monthDays);
    chart.data.labels = labels;
    chart.data.datasets[0].data = data;
    (chart.data.datasets[0] as any).backgroundColor = colors;
    chart.update('none');
  }
</script>

<div class="chart-section">
  <div class="label chart-label">
    {new Date().toLocaleString('default', { month: 'long' })} — Daily Cost
  </div>
  <div class="chart-wrap">
    <canvas bind:this={canvas}></canvas>
  </div>
</div>

<style>
  .chart-section { padding: 16px 14px 8px; }
  .chart-label { margin-bottom: 10px; }
  .chart-wrap { height: 80px; }
</style>

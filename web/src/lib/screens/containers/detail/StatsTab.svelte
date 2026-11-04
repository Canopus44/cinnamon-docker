<script lang="ts">
  import { untrack } from "svelte";
  import { Activity } from "lucide-svelte";
  import Button from "../../../components/Button.svelte";
  import ProgressBar from "../../../components/ProgressBar.svelte";
  import { stats } from "../../../stores/stats.svelte";
  import { formatBytes, formatPercent } from "../../../utils/format";
  import Sparkline from "./Sparkline.svelte";

  type Props = {
    containerId: string;
    running: boolean;
  };

  let { containerId, running }: Props = $props();

  const maxSamples = 60;

  let cpuHistory = $state<number[]>([]);
  let memoryHistory = $state<number[]>([]);

  const sample = $derived(stats.samples[containerId] ?? null);
  const error = $derived(stats.errors[containerId] ?? null);

  $effect(() => {
    if (!running) return;
    stats.start(containerId);
    return () => {
      void stats.stop(containerId);
    };
  });

  $effect(() => {
    if (!running) {
      cpuHistory = [];
      memoryHistory = [];
    }
  });

  $effect(() => {
    const current = sample;
    if (!current || current.kind !== "sample") return;
    untrack(() => {
      cpuHistory = [...cpuHistory, current.cpu].slice(-maxSamples);
      memoryHistory = [...memoryHistory, current.memoryPercent].slice(-maxSamples);
    });
  });

  function retry(): void {
    void stats.stop(containerId).then(() => {
      if (running) stats.start(containerId);
    });
  }
</script>

<div class="stats">
  {#if !running}
    <p class="stats__note">
      El contenedor está detenido; no hay muestras en vivo. Inícialo para ver métricas.
    </p>
  {/if}

  {#if error}
    <div class="stats__error" role="alert">
      <span class="stats__error-icon" aria-hidden="true">
        <Activity class="icon icon--md" />
      </span>
      <div>
        <p class="stats__error-title">No se pudieron leer las estadísticas</p>
        <p class="stats__error-message">{error.message}</p>
      </div>
      {#if running}
        <Button size="sm" variant="secondary" onclick={retry}>Reintentar</Button>
      {/if}
    </div>
  {/if}

  <dl class="stats__grid">
    <div class="stats__item">
      <dt>CPU</dt>
      <dd class="num">{sample ? formatPercent(sample.cpu) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>RAM usada</dt>
      <dd class="num">{sample ? formatBytes(sample.memoryUsed) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>RAM límite</dt>
      <dd class="num">{sample ? formatBytes(sample.memoryLimit) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>RAM</dt>
      <dd class="num">{sample ? formatPercent(sample.memoryPercent) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>Red RX</dt>
      <dd class="num">{sample ? formatBytes(sample.networkRx) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>Red TX</dt>
      <dd class="num">{sample ? formatBytes(sample.networkTx) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>Bloque lectura</dt>
      <dd class="num">{sample ? formatBytes(sample.blockRead) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>Bloque escritura</dt>
      <dd class="num">{sample ? formatBytes(sample.blockWrite) : "-"}</dd>
    </div>
    <div class="stats__item">
      <dt>PIDs</dt>
      <dd class="num">{sample ? String(sample.pids) : "-"}</dd>
    </div>
  </dl>

  {#if sample}
    <ProgressBar value={sample.memoryPercent} max={100} label="Uso de RAM" />
  {/if}

  <div class="stats__charts">
    <Sparkline values={cpuHistory} label="CPU" format={formatPercent} />
    <Sparkline values={memoryHistory} label="RAM" format={formatPercent} />
  </div>
</div>

<style>
  .stats {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  .stats__note {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .stats__error {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
  }

  .stats__error-icon {
    display: inline-flex;
    color: var(--color-danger-ink);
  }

  .stats__error-title {
    color: var(--color-text);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .stats__error-message {
    color: var(--color-danger-ink);
    font-size: var(--text-xs);
  }

  .stats__grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(var(--layout-panel-width), 1fr));
    gap: var(--space-3);
  }

  .stats__item {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-1);
  }

  .stats__item dt {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
  }

  .stats__item dd {
    color: var(--color-text);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  .stats__charts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(var(--layout-panel-width), 1fr));
    gap: var(--space-5);
  }
</style>

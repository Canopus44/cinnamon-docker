<script lang="ts">
  import { onMount } from "svelte";
  import { RefreshCw, Trash2 } from "lucide-svelte";
  import { normalizeError, systemDf } from "../../api/client";
  import type { AppError, SystemDiskUsageDto } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import ErrorState from "../../components/ErrorState.svelte";
  import Skeleton from "../../components/Skeleton.svelte";
  import { daemon } from "../../stores/daemon.svelte";
  import { formatBytes } from "../../utils/format";
  import StoragePruneDialog from "./StoragePruneDialog.svelte";

  let usage = $state<SystemDiskUsageDto | null>(null);
  let loading = $state(true);
  let error = $state<AppError | null>(null);
  let pruneOpen = $state(false);

  const numberFormat = new Intl.NumberFormat("es-ES");

  const categories = $derived.by(() => {
    const data = usage;
    if (!data) return [];
    return [
      { key: "images", label: "Imágenes", ...data.images },
      { key: "containers", label: "Contenedores", ...data.containers },
      { key: "volumes", label: "Volúmenes", ...data.volumes },
      { key: "buildCache", label: "Caché de build", ...data.buildCache },
    ];
  });

  const totals = $derived.by(() =>
    categories.reduce(
      (sum, category) => ({
        total: sum.total + category.total,
        reclaimable: sum.reclaimable + category.reclaimable,
      }),
      { total: 0, reclaimable: 0 },
    ),
  );

  const empty = $derived(
    categories.length > 0 &&
      categories.every(
        (category) => category.total === 0 && category.reclaimable === 0 && category.items === 0,
      ),
  );

  async function load(): Promise<void> {
    loading = true;
    error = null;
    try {
      usage = await systemDf();
    } catch (caught) {
      error = normalizeError(caught);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  let previousRunning: boolean | null = null;

  $effect(() => {
    const running = daemon.isRunning;
    if (running && previousRunning === false) void load();
    previousRunning = running;
  });
</script>

<div class="storage">
  <div class="storage__header">
    <p class="storage__hint">
      Uso de disco del daemon de Docker. Los datos se actualizan al entrar en Ajustes o al pulsar
      Refrescar.
    </p>
    <Button
      size="sm"
      variant="secondary"
      loading={loading}
      disabled={loading}
      onclick={() => void load()}
    >
      {#snippet icon()}
        <RefreshCw class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      Refrescar
    </Button>
  </div>

  {#if loading && !usage}
    <Skeleton rows={4} />
  {:else if error && !usage}
    <ErrorState
      title="No se pudo obtener el uso de disco"
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button size="sm" variant="secondary" onclick={() => void load()}>Reintentar</Button>
      {/snippet}
    </ErrorState>
  {:else if usage}
    {#if empty}
      <p class="storage__empty">Docker no informa uso de disco.</p>
    {:else}
      <ul class="storage__list">
        {#each categories as category (category.key)}
          <li class="storage__item">
            <p class="storage__name">{category.label}</p>
            <dl class="storage__metrics">
              <div>
                <dt>Total</dt>
                <dd class="num">{formatBytes(category.total)}</dd>
              </div>
              <div>
                <dt>Reclamable</dt>
                <dd class="num">{formatBytes(category.reclaimable)}</dd>
              </div>
              <div>
                <dt>Elementos</dt>
                <dd class="num">{numberFormat.format(category.items)}</dd>
              </div>
            </dl>
          </li>
        {/each}
      </ul>

      <dl class="storage__totals">
        <div>
          <dt>Total general</dt>
          <dd class="num">{formatBytes(totals.total)}</dd>
        </div>
        <div>
          <dt>Reclamable</dt>
          <dd class="num">{formatBytes(totals.reclaimable)}</dd>
        </div>
      </dl>
    {/if}

    {#if error}
      <div class="storage__error" role="alert">
        <p>No se pudo actualizar el uso de disco: {error.message}</p>
        <Button size="sm" variant="secondary" onclick={() => void load()}>Reintentar</Button>
      </div>
    {/if}
  {/if}

  <p class="storage__note">Las imágenes y los volúmenes se limpian desde sus propias secciones.</p>

  <div class="storage__actions">
    <Button size="sm" variant="danger" disabled={loading} onclick={() => (pruneOpen = true)}>
      {#snippet icon()}
        <Trash2 class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      Limpiar recursos sin usar
    </Button>
  </div>
</div>

<StoragePruneDialog bind:open={pruneOpen} onpruned={load} />

<style>
  .storage {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .storage__header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  .storage__hint {
    flex: 1 1 16rem;
    min-width: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .storage__list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .storage__item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
  }

  .storage__name {
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .storage__metrics {
    display: flex;
    gap: var(--space-4);
    flex-wrap: wrap;
    margin: 0;
    font-size: var(--text-xs);
  }

  .storage__metrics dt,
  .storage__totals dt {
    color: var(--color-text-subtle);
  }

  .storage__metrics dd,
  .storage__totals dd {
    margin: 0;
    color: var(--color-text);
  }

  .storage__totals {
    display: flex;
    gap: var(--space-4);
    flex-wrap: wrap;
    margin: 0;
    padding-top: var(--space-3);
    border-top: var(--border-width) solid var(--color-border);
    font-size: var(--text-sm);
  }

  .storage__totals > div {
    display: flex;
    gap: var(--space-2);
    align-items: baseline;
  }

  .storage__empty {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .storage__note {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .storage__error {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
  }

  .storage__actions {
    display: flex;
    gap: var(--control-gap);
    flex-wrap: wrap;
  }
</style>

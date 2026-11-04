<script lang="ts">
  import { Layers, RefreshCw } from "lucide-svelte";
  import Button from "../components/Button.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import Toolbar from "../components/Toolbar.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";

  const error = $derived(resources.errors.images);
</script>

<PageHeader title="Imágenes" subtitle="Imágenes almacenadas por el daemon de Docker." />

{#if daemon.status === null}
  <div class="panel">
    <Skeleton rows={6} />
  </div>
{:else if !daemon.isRunning}
  <DaemonOffScreen />
{:else}
  <Toolbar>
    {#snippet actions()}
      <Button
        size="sm"
        variant="secondary"
        loading={resources.loading.images}
        onclick={() => void resources.loadImages()}
      >
        {#snippet icon()}
          <RefreshCw class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Actualizar
      </Button>
    {/snippet}
  </Toolbar>

  {#if resources.loading.images}
    <div class="panel">
      <Skeleton rows={6} />
    </div>
  {:else if error}
    <ErrorState
      title="No se pudieron cargar las imágenes"
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button variant="secondary" onclick={() => void resources.loadImages()}>
          Reintentar
        </Button>
      {/snippet}
    </ErrorState>
  {:else if resources.images.length === 0}
    <EmptyState
      title="No hay imágenes"
      description="No se encontraron imágenes en el daemon de Docker."
    >
      {#snippet icon()}
        <Layers class="icon icon--lg" aria-hidden="true" />
      {/snippet}
      {#snippet action()}
        <Button variant="secondary" onclick={() => void resources.loadImages()}>
          Actualizar
        </Button>
      {/snippet}
    </EmptyState>
  {:else}
    <p class="loaded">{resources.images.length} imágenes cargadas.</p>
  {/if}
{/if}

<style>
  .panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .loaded {
    margin-top: var(--space-4);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }
</style>

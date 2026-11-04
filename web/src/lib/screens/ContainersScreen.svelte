<script lang="ts">
  import { Boxes, RefreshCw } from "lucide-svelte";
  import Button from "../components/Button.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import Toolbar from "../components/Toolbar.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";

  const error = $derived(resources.errors.containers);
</script>

<PageHeader title="Contenedores" subtitle="Contenedores del daemon de Docker." />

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
        loading={resources.loading.containers}
        onclick={() => void resources.loadContainers()}
      >
        {#snippet icon()}
          <RefreshCw class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Actualizar
      </Button>
    {/snippet}
  </Toolbar>

  {#if resources.loading.containers}
    <div class="panel">
      <Skeleton rows={6} />
    </div>
  {:else if error}
    <ErrorState
      title="No se pudieron cargar los contenedores"
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button variant="secondary" onclick={() => void resources.loadContainers()}>
          Reintentar
        </Button>
      {/snippet}
    </ErrorState>
  {:else if resources.containers.length === 0}
    <EmptyState
      title="No hay contenedores"
      description="No se encontraron contenedores en el daemon de Docker."
    >
      {#snippet icon()}
        <Boxes class="icon icon--lg" aria-hidden="true" />
      {/snippet}
      {#snippet action()}
        <Button variant="secondary" onclick={() => void resources.loadContainers()}>
          Actualizar
        </Button>
      {/snippet}
    </EmptyState>
  {:else}
    <p class="loaded">
      {resources.containers.length} contenedores cargados.
    </p>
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

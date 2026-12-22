<script lang="ts">
  import { Eraser, Network, Plus, RefreshCw } from "lucide-svelte";
  import { networkRemove, networksPrune, normalizeError } from "../api/client";
  import type { NetworkDto } from "../api/types";
  import Button from "../components/Button.svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import IconButton from "../components/IconButton.svelte";
  import Menu from "../components/Menu.svelte";
  import MenuItem from "../components/MenuItem.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import Toolbar from "../components/Toolbar.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { search } from "../stores/search.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import CreateNetworkDialog from "./networks/CreateNetworkDialog.svelte";
  import NetworkRow from "./networks/NetworkRow.svelte";

  let createOpen = $state(false);
  let pruneOpen = $state(false);
  let pruneBusy = $state(false);
  let deleteOpen = $state(false);
  let deleteBusy = $state(false);
  let deleteTarget = $state<NetworkDto | null>(null);

  const query = $derived(search.getQuery("networks"));
  const error = $derived(resources.errors.networks);
  const total = $derived(resources.networks.length);
  const loadingInitial = $derived(resources.loading.networks && total === 0);

  const filtered = $derived.by(() => {
    const needle = query.trim().toLocaleLowerCase("es");
    const items = needle
      ? resources.networks.filter((network) => matchesQuery(network, needle))
      : [...resources.networks];

    return items.sort((left, right) =>
      left.name.localeCompare(right.name, "es", { numeric: true, sensitivity: "base" }),
    );
  });

  const summary = $derived(
    filtered.length === total
      ? `${total} ${total === 1 ? "red" : "redes"}`
      : `${filtered.length} de ${total} redes`,
  );

  function matchesQuery(network: NetworkDto, needle: string): boolean {
    const labels = Object.entries(network.labels).flatMap(([key, value]) => [key, value]);
    return [network.name, network.driver, network.scope, ...network.subnets, ...labels]
      .join(" ")
      .toLocaleLowerCase("es")
      .includes(needle);
  }

  function openDetail(network: NetworkDto): void {
    router.navigate(`#/networks/${encodeURIComponent(network.name)}`);
  }

  function clearSearch(): void {
    search.clear("networks");
  }

  function requestDelete(network: NetworkDto): void {
    deleteTarget = network;
    deleteOpen = true;
  }

  async function removeNetwork(): Promise<void> {
    if (!deleteTarget || deleteBusy) return;
    const target = deleteTarget;
    deleteBusy = true;

    try {
      await networkRemove(target.name);
      toasts.push({ kind: "success", title: "Red eliminada", message: target.name });
      deleteOpen = false;
      deleteTarget = null;
      await resources.refresh("networks");
    } catch (caught) {
      const next = normalizeError(caught);
      const errorMessage =
        next.code === "conflict"
          ? "La red tiene contenedores conectados. Desconéctalos antes de eliminarla."
          : next.action ?? next.message;
      toasts.push({
        kind: "error",
        title: "No se pudo eliminar la red",
        message: errorMessage,
      });
    } finally {
      deleteBusy = false;
    }
  }

  async function pruneNetworks(): Promise<void> {
    if (pruneBusy) return;
    pruneBusy = true;

    try {
      const result = await networksPrune();
      const count = result.deleted.length;
      toasts.push({
        kind: "success",
        title: "Redes sin usar eliminadas",
        message:
          count === 0
            ? "No había redes sin usar."
            : `${count} ${count === 1 ? "red eliminada" : "redes eliminadas"}.`,
      });
      pruneOpen = false;
      await resources.refresh("networks");
    } catch (caught) {
      const error = normalizeError(caught);
      toasts.push({
        kind: "error",
        title: "No se pudieron limpiar las redes",
        message: error.action ?? error.message,
      });
    } finally {
      pruneBusy = false;
    }
  }
</script>

<PageHeader title="Redes" subtitle="Redes gestionadas por el daemon de Docker.">
  {#snippet actions()}
    <Button variant="primary" size="sm" onclick={() => (createOpen = true)}>
      {#snippet icon()}
        <Plus class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      Crear red
    </Button>

    <IconButton
      label="Refrescar redes"
      title="Refrescar redes"
      disabled={resources.loading.networks}
      onclick={() => void resources.refresh("networks")}
    >
      <RefreshCw class="icon icon--sm" aria-hidden="true" />
    </IconButton>

    <Menu label="Acciones de redes" align="end">
      <MenuItem onclick={() => (pruneOpen = true)}>
        {#snippet icon()}
          <Eraser class="icon icon--sm" />
        {/snippet}
        Limpiar redes sin usar
      </MenuItem>
    </Menu>
  {/snippet}
</PageHeader>

{#if daemon.status === null}
  <div class="networks__panel">
    <Skeleton rows={6} />
  </div>
{:else if !daemon.isRunning}
  <DaemonOffScreen />
{:else}
  <div class="networks">
    <Toolbar>
      {#snippet filters()}
        <span class="networks__count">{summary}</span>
      {/snippet}
    </Toolbar>

    {#if loadingInitial}
      <div class="networks__panel">
        <Skeleton rows={6} />
      </div>
    {:else if error}
      <ErrorState
        title="No se pudieron cargar las redes"
        message={error.message}
        details={error.detail ?? undefined}
      >
        {#snippet action()}
          <Button variant="secondary" onclick={() => void resources.refresh("networks")}>
            Reintentar
          </Button>
        {/snippet}
      </ErrorState>
    {:else if total === 0}
      <EmptyState
        title="No hay redes"
        description="Crea una red para conectar contenedores entre sí."
      >
        {#snippet icon()}
          <Network class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="primary" onclick={() => (createOpen = true)}>Crear red</Button>
        {/snippet}
      </EmptyState>
    {:else if filtered.length === 0}
      <EmptyState
        title="Sin resultados"
        description={`Ninguna red coincide con "${query}".`}
      >
        {#snippet icon()}
          <Network class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="secondary" onclick={clearSearch}>Limpiar búsqueda</Button>
        {/snippet}
      </EmptyState>
    {:else}
      <div class="networks__table-wrap">
        <table class="networks__table">
          <caption class="sr-only">Redes del daemon de Docker</caption>
          <thead>
            <tr>
              <th scope="col">Nombre</th>
              <th scope="col" class="net-col-driver">Driver</th>
              <th scope="col" class="net-col-scope">Ámbito</th>
              <th scope="col" class="net-col-subnet">Subred</th>
              <th scope="col" class="net-col-created">Creada</th>
              <th scope="col" class="net-col-actions">Acciones</th>
            </tr>
          </thead>
          <tbody>
            {#each filtered as network (network.id)}
              <NetworkRow network={network} onopen={openDetail} ondelete={requestDelete} />
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </div>
{/if}

<CreateNetworkDialog bind:open={createOpen} />

<ConfirmDialog
  bind:open={pruneOpen}
  title="Limpiar redes sin usar"
  message="Se eliminarán las redes que no use ningún contenedor. Esta acción no se puede deshacer."
  confirmLabel="Limpiar"
  busy={pruneBusy}
  onconfirm={() => void pruneNetworks()}
/>

<ConfirmDialog
  bind:open={deleteOpen}
  title="Eliminar red"
  message={`Se eliminará la red "${deleteTarget?.name ?? ""}". Esta acción no se puede deshacer.`}
  confirmLabel="Eliminar"
  busy={deleteBusy}
  onconfirm={() => void removeNetwork()}
  onclose={() => {
    if (!deleteBusy) deleteTarget = null;
  }}
/>

<style>
  .networks {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-top: var(--space-5);
    min-width: 0;
  }

  .networks__panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .networks__count {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  .networks__table-wrap {
    max-height: calc(var(--layout-row-height) * 14);
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .networks__table {
    width: 100%;
    border-collapse: collapse;
  }

  .networks__table th {
    position: sticky;
    top: 0;
    z-index: var(--z-sticky);
    padding: var(--space-2) var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    background: var(--color-surface-2);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    text-align: left;
    white-space: nowrap;
  }

  .net-col-actions {
    text-align: right;
  }

  @media (max-width: 980px) {
    .net-col-created {
      display: none;
    }
  }

  @media (max-width: 760px) {
    .net-col-scope {
      display: none;
    }
  }

  @media (max-width: 640px) {
    .net-col-subnet,
    .net-col-driver {
      display: none;
    }
  }
</style>

<script lang="ts">
  import { Boxes, Layers, RefreshCw, Search } from "lucide-svelte";
  import { SvelteSet } from "svelte/reactivity";
  import type { ContainerAction } from "../api/client";
  import type { ContainerDto, StatsEvent } from "../api/types";
  import Button from "../components/Button.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import { containerActions } from "../containers/actions";
  import {
    isActiveState,
    shortContainerId,
    stateRank,
    type ContainerFilter,
    type ContainerSortKey,
  } from "../containers/format";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { search } from "../stores/search.svelte";
  import { stats } from "../stores/stats.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import ContainerBulkBar from "./containers/ContainerBulkBar.svelte";
  import ContainerDeleteDialog from "./containers/ContainerDeleteDialog.svelte";
  import ContainerTable from "./containers/ContainerTable.svelte";
  import ContainerToolbar from "./containers/ContainerToolbar.svelte";

  let filter = $state<ContainerFilter>("all");
  let sort = $state<ContainerSortKey>("name");
  let grouped = $state(false);
  let deleteTargets = $state<ContainerDto[] | null>(null);
  let deleting = $state(false);

  const selected = new SvelteSet<string>();

  const error = $derived(resources.errors.containers);
  const containers = $derived(resources.containers);
  const query = $derived(search.getQuery("containers"));
  const normalizedQuery = $derived(query.trim().toLowerCase());

  const filtered = $derived(
    containers.filter(
      (container) =>
        matchesFilter(container.state, filter) &&
        matchesQuery(container, normalizedQuery),
    ),
  );

  const sorted = $derived.by(() => {
    const items = filtered.map((container, index) => ({ container, index }));
    items.sort((a, b) => compare(a.container, b.container) || a.index - b.index);
    return items.map((item) => item.container);
  });

  const selectedContainers = $derived(containers.filter((container) => selected.has(container.id)));
  const canStart = $derived(selectedContainers.some((container) => !isActiveState(container.state)));
  const canStop = $derived(selectedContainers.some((container) => isActiveState(container.state)));

  const loadingInitial = $derived(resources.loading.containers && containers.length === 0);
  const ready = $derived(
    daemon.isRunning &&
      !error &&
      !loadingInitial &&
      containers.length > 0 &&
      filtered.length > 0,
  );

  function matchesFilter(state: string, value: ContainerFilter): boolean {
    if (value === "all") return true;
    return value === "running" ? isActiveState(state) : !isActiveState(state);
  }

  function matchesQuery(container: ContainerDto, value: string): boolean {
    if (!value) return true;
    const haystack = [
      container.name,
      container.image,
      shortContainerId(container.id),
      container.composeProject ?? "",
      container.composeService ?? "",
    ]
      .join(" ")
      .toLowerCase();
    return haystack.includes(value);
  }

  function compareSamples(
    a: ContainerDto,
    b: ContainerDto,
    pick: (sample: StatsEvent) => number,
  ): number {
    const sampleA = stats.sample(a.id);
    const sampleB = stats.sample(b.id);
    if (!sampleA && !sampleB) return 0;
    if (!sampleA) return 1;
    if (!sampleB) return -1;
    return pick(sampleB) - pick(sampleA);
  }

  function compare(a: ContainerDto, b: ContainerDto): number {
    switch (sort) {
      case "name":
        return a.name.localeCompare(b.name, "es", { numeric: true, sensitivity: "base" });
      case "state":
        return stateRank(a.state) - stateRank(b.state);
      case "cpu":
        return compareSamples(a, b, (sample) => sample.cpu);
      case "ram":
        return compareSamples(a, b, (sample) => sample.memoryPercent);
      case "created":
        return b.created - a.created;
    }
  }

  function setQuery(value: string): void {
    search.setQuery("containers", value);
  }

  function setFilter(value: ContainerFilter): void {
    if (value === filter) return;
    filter = value;
    selected.clear();
  }

  function resetFilters(): void {
    search.clear("containers");
    filter = "all";
    selected.clear();
  }

  function bulk(action: ContainerAction): void {
    const ids = selectedContainers
      .filter((container) =>
        action === "start" ? !isActiveState(container.state) : isActiveState(container.state),
      )
      .map((container) => container.id);
    if (ids.length > 0) void containerActions.runMany(ids, action);
  }

  function askDelete(container: ContainerDto): void {
    deleteTargets = [container];
  }

  function askDeleteSelection(): void {
    if (selectedContainers.length > 0) deleteTargets = selectedContainers;
  }

  function clearSelection(): void {
    selected.clear();
  }

  async function confirmDelete(removeVolumes: boolean): Promise<void> {
    const targets = deleteTargets;
    if (!targets || targets.length === 0) {
      deleteTargets = null;
      return;
    }

    deleting = true;
    try {
      await containerActions.remove(targets, removeVolumes);
      for (const target of targets) selected.delete(target.id);
    } finally {
      deleting = false;
      deleteTargets = null;
    }
  }
</script>

<div class="screen" class:screen--fill={ready}>
  <PageHeader title="Contenedores" subtitle="Todos los contenedores del daemon">
    {#snippet actions()}
      <Button
        size="sm"
        variant="secondary"
        loading={resources.loading.containers}
        onclick={() => void resources.refresh("containers")}
      >
        {#snippet icon()}
          <RefreshCw class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Actualizar
      </Button>
    {/snippet}
  </PageHeader>

  {#if daemon.status === null}
    <div class="panel">
      <Skeleton rows={8} />
    </div>
  {:else if !daemon.isRunning}
    <DaemonOffScreen />
  {:else if loadingInitial}
    <div class="panel">
      <Skeleton rows={8} />
    </div>
  {:else if error}
    <ErrorState
      title="No se pudieron cargar los contenedores"
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button variant="secondary" onclick={() => void resources.refresh("containers")}>
          Reintentar
        </Button>
      {/snippet}
    </ErrorState>
  {:else if containers.length === 0}
    <EmptyState
      title="No hay contenedores"
      description="No se encontraron contenedores en el daemon de Docker."
    >
      {#snippet icon()}
        <Boxes class="icon icon--lg" aria-hidden="true" />
      {/snippet}
      {#snippet action()}
        <div class="empty-actions">
          <Button
            variant="secondary"
            loading={resources.loading.containers}
            onclick={() => void resources.refresh("containers")}
          >
            Actualizar
          </Button>
          <Button variant="secondary" onclick={() => router.navigate("#/images")}>
            {#snippet icon()}
              <Layers class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Ver imágenes
          </Button>
        </div>
      {/snippet}
    </EmptyState>
  {:else}
    <ContainerToolbar
      {query}
      {filter}
      {sort}
      {grouped}
      count={filtered.length}
      total={containers.length}
      onquery={setQuery}
      onfilter={setFilter}
      onsort={(value) => (sort = value)}
      ongrouped={(value) => (grouped = value)}
    />

    {#if filtered.length === 0}
      <EmptyState
        title="Sin resultados"
        description="Ningún contenedor coincide con la búsqueda ni con los filtros."
      >
        {#snippet icon()}
          <Search class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="secondary" onclick={resetFilters}>Limpiar búsqueda y filtros</Button>
        {/snippet}
      </EmptyState>
    {:else}
      <ContainerTable
        containers={sorted}
        {grouped}
        {selected}
        ondelete={askDelete}
      />
    {/if}

    {#if selectedContainers.length > 0}
      <ContainerBulkBar
        count={selectedContainers.length}
        {canStart}
        {canStop}
        onstart={() => bulk("start")}
        onstop={() => bulk("stop")}
        onrestart={() => bulk("restart")}
        ondelete={askDeleteSelection}
        onclear={clearSelection}
      />
    {/if}
  {/if}
</div>

<ContainerDeleteDialog
  open={deleteTargets !== null}
  targets={deleteTargets ?? []}
  busy={deleting}
  onconfirm={(removeVolumes) => void confirmDelete(removeVolumes)}
  onclose={() => (deleteTargets = null)}
/>

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .screen--fill {
    height: calc(100dvh - var(--layout-topbar-height) - (var(--space-6) * 2));
  }

  .panel {
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .empty-actions {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    flex-wrap: wrap;
  }
</style>

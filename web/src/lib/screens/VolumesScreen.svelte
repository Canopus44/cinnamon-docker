<script lang="ts">
  import { Copy, Eraser, HardDrive, Plus, RefreshCw, Trash2 } from "lucide-svelte";
  import { normalizeError, volumeRemove, volumeUsage } from "../api/client";
  import type { VolumeDto } from "../api/types";
  import Button from "../components/Button.svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import ContextMenu from "../components/ContextMenu.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import IconButton from "../components/IconButton.svelte";
  import Menu from "../components/Menu.svelte";
  import MenuItem from "../components/MenuItem.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SearchField from "../components/SearchField.svelte";
  import SegmentedControl from "../components/SegmentedControl.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import Toolbar from "../components/Toolbar.svelte";
  import VirtualList from "../components/VirtualList.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { search } from "../stores/search.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import { copyText } from "./volumes/clipboard";
  import CreateVolumeDialog from "./volumes/CreateVolumeDialog.svelte";
  import PruneVolumesDialog from "./volumes/PruneVolumesDialog.svelte";
  import VolumeDeleteDialog from "./volumes/VolumeDeleteDialog.svelte";
  import VolumeRow from "./volumes/VolumeRow.svelte";

  // Coincide con --layout-row-height (2.5rem) que usa la fila.
  const ROW_HEIGHT = 40;

  const sortOptions = [
    { value: "name", label: "Nombre" },
    { value: "size", label: "Tamaño" },
    { value: "usage", label: "En uso" },
  ];

  let query = $state(search.getQuery("volumes"));
  let sort = $state("name");
  let selected = $state<Set<string>>(new Set());
  let usage = $state<Record<string, string[]>>({});
  let usageGeneration = 0;

  let createOpen = $state(false);
  let pruneOpen = $state(false);
  let deleteOpen = $state(false);
  let deleteTarget = $state<VolumeDto | null>(null);
  let bulkConfirmOpen = $state(false);
  let bulkBusy = $state(false);
  let contextMenu = $state<{ volume: VolumeDto; x: number; y: number } | null>(null);
  let selectAllEl = $state<HTMLInputElement | null>(null);

  const error = $derived(resources.errors.volumes);

  const filtered = $derived.by(() => {
    const needle = query.trim().toLocaleLowerCase("es");
    const items = needle
      ? resources.volumes.filter((volume) =>
          [volume.name, volume.driver, volume.mountpoint].some((value) =>
            value.toLocaleLowerCase("es").includes(needle),
          ),
        )
      : [...resources.volumes];

    return items.sort((left, right) => {
      if (sort === "size") return (right.size ?? -1) - (left.size ?? -1);
      if (sort === "usage") return (right.refCount ?? -1) - (left.refCount ?? -1);
      return left.name.localeCompare(right.name, "es");
    });
  });

  const selectedVolumes = $derived(filtered.filter((volume) => selected.has(volume.name)));
  const allSelected = $derived(
    filtered.length > 0 && selectedVolumes.length === filtered.length,
  );

  $effect(() => {
    if (!selectAllEl) return;
    selectAllEl.indeterminate = selectedVolumes.length > 0 && !allSelected;
  });

  // Los nombres en uso solo se piden para los volúmenes que Docker marca como usados.
  $effect(() => {
    const used = resources.volumes.filter((volume) => (volume.refCount ?? 0) > 0);
    const generation = ++usageGeneration;

    if (used.length === 0) {
      usage = {};
      return;
    }

    void Promise.all(
      used.map(async (volume) => {
        try {
          return [volume.name, await volumeUsage(volume.name)] as const;
        } catch {
          return [volume.name, []] as const;
        }
      }),
    ).then((entries) => {
      if (generation !== usageGeneration) return;
      usage = Object.fromEntries(entries);
    });
  });

  function onSearchInput(value: string): void {
    query = value;
    search.setQuery("volumes", value);
  }

  function clearSearch(): void {
    query = "";
    search.clear("volumes");
  }

  function setSelected(name: string, value: boolean): void {
    const next = new Set(selected);
    if (value) next.add(name);
    else next.delete(name);
    selected = next;
  }

  function toggleAll(value: boolean): void {
    selected = value ? new Set(filtered.map((volume) => volume.name)) : new Set();
  }

  function openDetail(volume: VolumeDto): void {
    router.navigate(router.hashFor({ section: "volumes", id: volume.name, tab: null }));
  }

  function requestDelete(volume: VolumeDto): void {
    deleteTarget = volume;
    deleteOpen = true;
    contextMenu = null;
  }

  function openContextMenu(event: MouseEvent, volume: VolumeDto): void {
    event.preventDefault();
    contextMenu = { volume, x: event.clientX, y: event.clientY };
  }

  async function removeSelected(): Promise<void> {
    bulkBusy = true;
    let removed = 0;
    let skipped = 0;
    let failed = 0;

    for (const volume of selectedVolumes) {
      try {
        const used = await volumeUsage(volume.name);
        if (used.length > 0) {
          skipped += 1;
          continue;
        }
        await volumeRemove(volume.name, false);
        removed += 1;
      } catch {
        failed += 1;
      }
    }

    bulkBusy = false;
    bulkConfirmOpen = false;
    selected = new Set();
    await resources.refresh("volumes");

    const parts = [`${removed} ${removed === 1 ? "eliminado" : "eliminados"}`];
    if (skipped > 0) {
      parts.push(`${skipped} ${skipped === 1 ? "omitido" : "omitidos"} por estar en uso`);
    }
    if (failed > 0) parts.push(`${failed} con error`);

    toasts.push({
      kind: failed > 0 ? "error" : skipped > 0 ? "warning" : "success",
      title: "Eliminación en lote",
      message: parts.join(", "),
    });
  }
</script>

<PageHeader title="Volúmenes" subtitle="Volúmenes gestionados por el daemon de Docker.">
  {#snippet actions()}
    <Button variant="primary" size="sm" onclick={() => (createOpen = true)}>
      {#snippet icon()}
        <Plus class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      Crear volumen
    </Button>

    <IconButton
      label="Refrescar volúmenes"
      title="Refrescar volúmenes"
      disabled={resources.loading.volumes}
      onclick={() => void resources.refresh("volumes")}
    >
      <RefreshCw class="icon icon--sm" aria-hidden="true" />
    </IconButton>

    <Menu label="Acciones de volúmenes" align="end">
      <MenuItem onclick={() => (pruneOpen = true)}>
        {#snippet icon()}
          <Eraser class="icon icon--sm" />
        {/snippet}
        Limpiar volúmenes sin usar
      </MenuItem>
    </Menu>
  {/snippet}
</PageHeader>

{#if daemon.status === null}
  <div class="volumes__panel">
    <Skeleton rows={6} />
  </div>
{:else if !daemon.isRunning}
  <DaemonOffScreen />
{:else}
  <div class="volumes">
    <Toolbar>
      {#snippet search()}
        <SearchField
          label="Buscar volúmenes"
          placeholder="Buscar por nombre, driver o punto de montaje"
          bind:value={query}
          oninput={onSearchInput}
        />
      {/snippet}

      {#snippet filters()}
        <SegmentedControl
          label="Ordenar volúmenes"
          options={sortOptions}
          bind:value={sort}
        />
        <span class="volumes__count">
          {filtered.length} de {resources.volumes.length}
        </span>
      {/snippet}
    </Toolbar>

    {#if resources.loading.volumes && resources.volumes.length === 0}
      <div class="volumes__panel">
        <Skeleton rows={6} />
      </div>
    {:else if error}
      <ErrorState
        title="No se pudieron cargar los volúmenes"
        message={error.message}
        details={error.detail ?? undefined}
      >
        {#snippet action()}
          <Button variant="secondary" onclick={() => void resources.refresh("volumes")}>
            Reintentar
          </Button>
        {/snippet}
      </ErrorState>
    {:else if resources.volumes.length === 0}
      <EmptyState
        title="No hay volúmenes"
        description="Crea un volumen para conservar datos entre contenedores."
      >
        {#snippet icon()}
          <HardDrive class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="primary" onclick={() => (createOpen = true)}>Crear volumen</Button>
        {/snippet}
      </EmptyState>
    {:else if filtered.length === 0}
      <EmptyState
        title="Sin resultados"
        description={`Ningún volumen coincide con "${query}".`}
      >
        {#snippet icon()}
          <HardDrive class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="secondary" onclick={clearSearch}>Limpiar búsqueda</Button>
        {/snippet}
      </EmptyState>
    {:else}
      {#if selectedVolumes.length > 0}
        <div class="volumes__bulk" role="region" aria-label="Acciones sobre la selección">
          <span class="volumes__bulk-count">{selectedVolumes.length} seleccionados</span>
          <div class="volumes__bulk-actions">
            <Button
              variant="danger"
              size="sm"
              loading={bulkBusy}
              onclick={() => (bulkConfirmOpen = true)}
            >
              Eliminar
            </Button>
            <Button variant="secondary" size="sm" disabled={bulkBusy} onclick={() => (selected = new Set())}>
              Limpiar selección
            </Button>
          </div>
        </div>
      {/if}

      <div class="volumes__table">
        <div class="volumes__head">
          <span class="volumes__head-select">
            <input
              bind:this={selectAllEl}
              class="volumes__checkbox"
              type="checkbox"
              aria-label="Seleccionar todos los volúmenes"
              checked={allSelected}
              onchange={(event) => toggleAll(event.currentTarget.checked)}
            />
          </span>
          <span>Nombre</span>
          <span class="volumes__head-driver">Driver</span>
          <span class="volumes__head-size">Tamaño</span>
          <span>En uso</span>
          <span class="volumes__head-mount">Punto de montaje</span>
          <span class="volumes__head-actions">Acciones</span>
        </div>

        <div class="volumes__list">
          <VirtualList items={filtered} rowHeight={ROW_HEIGHT} label="Volúmenes">
            {#snippet row(volume)}
              <VolumeRow
                {volume}
                selected={selected.has(volume.name)}
                usedBy={usage[volume.name] ?? []}
                onselect={setSelected}
                onopen={openDetail}
                ondelete={requestDelete}
                onopenmenu={openContextMenu}
              />
            {/snippet}
          </VirtualList>
        </div>
      </div>
    {/if}
  </div>
{/if}

{#if contextMenu}
  {@const target = contextMenu}
  <ContextMenu
    x={target.x}
    y={target.y}
    open
    label={`Acciones de ${target.volume.name}`}
    onclose={() => (contextMenu = null)}
  >
    <MenuItem onclick={() => void copyText(target.volume.name, "Nombre copiado")}>
      {#snippet icon()}
        <Copy class="icon icon--sm" />
      {/snippet}
      Copiar nombre
    </MenuItem>
    <MenuItem
      disabled={!target.volume.mountpoint}
      onclick={() => void copyText(target.volume.mountpoint, "Punto de montaje copiado")}
    >
      {#snippet icon()}
        <Copy class="icon icon--sm" />
      {/snippet}
      Copiar punto de montaje
    </MenuItem>
    <MenuItem separator />
    <MenuItem destructive onclick={() => requestDelete(target.volume)}>
      {#snippet icon()}
        <Trash2 class="icon icon--sm" />
      {/snippet}
      Eliminar
    </MenuItem>
  </ContextMenu>
{/if}

<CreateVolumeDialog bind:open={createOpen} oncreated={() => void resources.refresh("volumes")} />

<PruneVolumesDialog
  bind:open={pruneOpen}
  volumes={resources.volumes}
  onpruned={() => void resources.refresh("volumes")}
/>

<VolumeDeleteDialog
  bind:open={deleteOpen}
  name={deleteTarget?.name ?? null}
  refCount={deleteTarget?.refCount ?? null}
  onremoved={() => {
    deleteTarget = null;
    void resources.refresh("volumes");
  }}
/>

<ConfirmDialog
  bind:open={bulkConfirmOpen}
  title="Eliminar volúmenes"
  message="Se eliminarán los volúmenes seleccionados que no estén en uso. Los que estén en uso se omitirán."
  confirmLabel="Eliminar"
  busy={bulkBusy}
  onconfirm={() => void removeSelected()}
/>

<style>
  .volumes {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-top: var(--space-5);
    min-width: 0;
  }

  .volumes__panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .volumes__count {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  .volumes__bulk {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--control-gap);
    flex-wrap: wrap;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-selected-border);
    border-radius: var(--radius-md);
    background: var(--color-selected-bg);
  }

  .volumes__bulk-count {
    color: var(--color-text);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .volumes__bulk-actions {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
  }

  .volumes__table {
    --vol-columns: var(--space-8) minmax(0, 1.6fr) minmax(0, 0.5fr) calc(var(--space-12) * 1.6)
      calc(var(--space-12) * 1.4) minmax(0, 1.8fr) calc(var(--icon-button-size) * 3);
    display: flex;
    flex-direction: column;
    height: calc(var(--layout-row-height) * 12);
    min-width: 0;
    overflow: hidden;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .volumes__head {
    display: grid;
    grid-template-columns: var(--vol-columns);
    align-items: center;
    gap: var(--space-3);
    height: var(--control-height-lg);
    padding: 0 var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    background: var(--color-surface-2);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .volumes__head-select {
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .volumes__checkbox {
    width: var(--icon-size-md);
    height: var(--icon-size-md);
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .volumes__head-size {
    text-align: right;
  }

  .volumes__head-actions {
    text-align: right;
  }

  .volumes__list {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  @media (max-width: 1100px) {
    .volumes__table {
      --vol-columns: var(--space-8) minmax(0, 1.6fr) minmax(0, 0.5fr)
        calc(var(--space-12) * 1.6) calc(var(--space-12) * 1.4) calc(var(--icon-button-size) * 3);
    }

    .volumes__head-mount {
      display: none;
    }
  }

  @media (max-width: 880px) {
    .volumes__table {
      --vol-columns: var(--space-8) minmax(0, 1.6fr) calc(var(--space-12) * 1.6)
        calc(var(--space-12) * 1.4) calc(var(--icon-button-size) * 3);
    }

    .volumes__head-driver {
      display: none;
    }
  }
</style>

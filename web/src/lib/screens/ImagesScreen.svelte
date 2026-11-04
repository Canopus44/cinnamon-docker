<script lang="ts">
  import { Copy, Download, Eraser, Eye, History, Layers, Play, RefreshCw, Search, Trash2 } from "lucide-svelte";
  import { SvelteSet } from "svelte/reactivity";
  import type { ImageDto } from "../api/types";
  import Button from "../components/Button.svelte";
  import ContextMenu from "../components/ContextMenu.svelte";
  import EmptyState from "../components/EmptyState.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import IconButton from "../components/IconButton.svelte";
  import Menu from "../components/Menu.svelte";
  import MenuItem from "../components/MenuItem.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SearchField from "../components/SearchField.svelte";
  import SegmentedControl, { type SegmentOption } from "../components/SegmentedControl.svelte";
  import Select, { type SelectOption } from "../components/Select.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import Toolbar from "../components/Toolbar.svelte";
  import VirtualList from "../components/VirtualList.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { search } from "../stores/search.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import { requestImageTab } from "./images/detailTab";
  import { imageReference, imageTarget } from "./images/format";
  import ImageDeleteDialog from "./images/ImageDeleteDialog.svelte";
  import ImageRow from "./images/ImageRow.svelte";
  import PruneImagesDialog, { type PruneMode } from "./images/PruneImagesDialog.svelte";
  import PullImageDialog from "./images/PullImageDialog.svelte";
  import RunImageDialog from "./images/RunImageDialog.svelte";

  // Coincide con --layout-row-height (2.5rem) que usa la fila.
  const ROW_HEIGHT = 40;

  type ImageFilter = "all" | "used" | "unused" | "dangling";
  type ImageSort = "name" | "size" | "created";

  const filterOptions: SegmentOption[] = [
    { value: "all", label: "Todas" },
    { value: "used", label: "En uso" },
    { value: "unused", label: "Sin usar" },
    { value: "dangling", label: "Colgantes" },
  ];

  const sortOptions: SelectOption[] = [
    { value: "name", label: "Nombre" },
    { value: "size", label: "Tamaño" },
    { value: "created", label: "Creada" },
  ];

  let filter = $state<ImageFilter>("all");
  let sort = $state<ImageSort>("name");
  let selectAllEl = $state<HTMLInputElement | null>(null);

  let pullOpen = $state(false);
  let runOpen = $state(false);
  let runReference = $state("");
  let deleteOpen = $state(false);
  let deleteTargets = $state<ImageDto[] | null>(null);
  let pruneOpen = $state(false);
  let pruneMode = $state<PruneMode>("dangling");
  let contextMenu = $state<{ image: ImageDto; x: number; y: number } | null>(null);

  const selected = new SvelteSet<string>();

  const error = $derived(resources.errors.images);
  const total = $derived(resources.images.length);
  const query = $derived(search.getQuery("images"));
  const loadingInitial = $derived(resources.loading.images && total === 0);

  const filtered = $derived.by(() => {
    const needle = query.trim().toLocaleLowerCase("es");
    const items = resources.images.filter(
      (image) => matchesFilter(image) && matchesQuery(image, needle),
    );
    return items.sort(compareImages);
  });

  const selectedImages = $derived(
    resources.images.filter((image) => selected.has(image.id)),
  );
  const allSelected = $derived(
    filtered.length > 0 && filtered.every((image) => selected.has(image.id)),
  );
  const filteredSelected = $derived(
    filtered.filter((image) => selected.has(image.id)).length,
  );

  const summary = $derived(
    filtered.length === total
      ? `${total} ${total === 1 ? "imagen" : "imágenes"}`
      : `${filtered.length} de ${total} imágenes`,
  );

  $effect(() => {
    if (!selectAllEl) return;
    selectAllEl.indeterminate = filteredSelected > 0 && !allSelected;
  });

  function matchesFilter(image: ImageDto): boolean {
    switch (filter) {
      case "used":
        return image.containers > 0;
      case "unused":
        return image.containers === 0;
      case "dangling":
        return image.dangling;
      case "all":
        return true;
    }
  }

  function matchesQuery(image: ImageDto, needle: string): boolean {
    if (!needle) return true;
    return [imageReference(image), image.id, ...image.tags]
      .join(" ")
      .toLocaleLowerCase("es")
      .includes(needle);
  }

  function compareImages(a: ImageDto, b: ImageDto): number {
    if (sort === "size") return b.size - a.size;
    if (sort === "created") return b.created - a.created;
    return imageReference(a).localeCompare(imageReference(b), "es", {
      numeric: true,
      sensitivity: "base",
    });
  }

  function isImageFilter(value: string): value is ImageFilter {
    return (
      value === "all" || value === "used" || value === "unused" || value === "dangling"
    );
  }

  function isImageSort(value: string): value is ImageSort {
    return value === "name" || value === "size" || value === "created";
  }

  function onSearchInput(value: string): void {
    search.setQuery("images", value);
  }

  function setFilter(value: ImageFilter): void {
    if (value === filter) return;
    filter = value;
    selected.clear();
  }

  function onFilterChange(value: string): void {
    if (isImageFilter(value)) setFilter(value);
  }

  function onSortChange(value: string): void {
    if (isImageSort(value)) sort = value;
  }

  function resetFilters(): void {
    search.clear("images");
    filter = "all";
    selected.clear();
  }

  function toggle(id: string): void {
    if (selected.has(id)) selected.delete(id);
    else selected.add(id);
  }

  function toggleAll(value: boolean): void {
    if (value) {
      for (const image of filtered) selected.add(image.id);
      return;
    }
    for (const image of filtered) selected.delete(image.id);
  }

  function openImage(image: ImageDto): void {
    contextMenu = null;
    router.navigate(`#/images/${encodeURIComponent(image.id)}`);
  }

  function inspectImage(image: ImageDto): void {
    contextMenu = null;
    requestImageTab(image.id, "inspect");
    openImage(image);
  }

  function historyImage(image: ImageDto): void {
    contextMenu = null;
    requestImageTab(image.id, "history");
    openImage(image);
  }

  function openRun(image: ImageDto): void {
    contextMenu = null;
    runReference = imageTarget(image);
    runOpen = true;
  }

  function copyImageId(image: ImageDto): void {
    contextMenu = null;
    void navigator.clipboard
      .writeText(image.id)
      .then(() => toasts.push({ kind: "success", title: "ID copiado" }))
      .catch(() => toasts.push({ kind: "error", title: "No se pudo copiar el ID" }));
  }

  function requestDelete(images: ImageDto[]): void {
    if (images.length === 0) return;
    contextMenu = null;
    deleteTargets = images;
    deleteOpen = true;
  }

  function openContext(image: ImageDto, x: number, y: number): void {
    contextMenu = { image, x, y };
  }

  function openPrune(mode: PruneMode): void {
    pruneMode = mode;
    pruneOpen = true;
  }

  function runSelection(): void {
    const [only] = selectedImages;
    if (selectedImages.length !== 1 || !only) return;
    openRun(only);
  }

  function clearSelection(): void {
    selected.clear();
  }

  function handleRemoved(): void {
    for (const image of deleteTargets ?? []) selected.delete(image.id);
  }

  function handleContainerCreated(id: string): void {
    runOpen = false;
    void resources.refresh("containers");
    router.navigate(`#/containers/${encodeURIComponent(id)}/logs`);
  }
</script>

<PageHeader title="Imágenes" subtitle="Imágenes almacenadas por el daemon de Docker.">
  {#snippet actions()}
    <Button variant="primary" size="sm" onclick={() => (pullOpen = true)}>
      {#snippet icon()}
        <Download class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      Descargar imagen
    </Button>

    <IconButton
      label="Refrescar imágenes"
      title="Refrescar imágenes"
      disabled={resources.loading.images}
      onclick={() => void resources.refresh("images")}
    >
      <RefreshCw class="icon icon--sm" aria-hidden="true" />
    </IconButton>

    <Menu label="Acciones de imágenes" align="end">
      <MenuItem onclick={() => openPrune("dangling")}>
        {#snippet icon()}
          <Eraser class="icon icon--sm" />
        {/snippet}
        Limpiar imágenes colgantes
      </MenuItem>
      <MenuItem onclick={() => openPrune("unused")}>
        {#snippet icon()}
          <Trash2 class="icon icon--sm" />
        {/snippet}
        Eliminar imágenes sin usar
      </MenuItem>
    </Menu>
  {/snippet}
</PageHeader>

{#if daemon.status === null}
  <div class="images__panel">
    <Skeleton rows={6} />
  </div>
{:else if !daemon.isRunning}
  <DaemonOffScreen />
{:else}
  <div class="images">
    <Toolbar>
      {#snippet search()}
        <SearchField
          label="Buscar imágenes"
          placeholder="Buscar por etiqueta o ID"
          value={query}
          oninput={onSearchInput}
        />
      {/snippet}

      {#snippet filters()}
        <SegmentedControl
          label="Filtrar imágenes"
          options={filterOptions}
          value={filter}
          onchange={onFilterChange}
        />

        <Select
          label="Ordenar por"
          options={sortOptions}
          value={sort}
          onchange={onSortChange}
        />

        <span class="images__count">{summary}</span>
      {/snippet}
    </Toolbar>

    {#if loadingInitial}
      <div class="images__panel">
        <Skeleton rows={6} />
      </div>
    {:else if error}
      <ErrorState
        title="No se pudieron cargar las imágenes"
        message={error.message}
        details={error.detail ?? undefined}
      >
        {#snippet action()}
          <Button variant="secondary" onclick={() => void resources.refresh("images")}>
            Reintentar
          </Button>
        {/snippet}
      </ErrorState>
    {:else if total === 0}
      <EmptyState
        title="No hay imágenes"
        description="Descarga una imagen para empezar a crear contenedores."
      >
        {#snippet icon()}
          <Layers class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="primary" onclick={() => (pullOpen = true)}>
            {#snippet icon()}
              <Download class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Descargar imagen
          </Button>
        {/snippet}
      </EmptyState>
    {:else if filtered.length === 0}
      <EmptyState
        title="Sin resultados"
        description="Ninguna imagen coincide con la búsqueda ni con los filtros."
      >
        {#snippet icon()}
          <Search class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="secondary" onclick={resetFilters}>
            Limpiar búsqueda y filtros
          </Button>
        {/snippet}
      </EmptyState>
    {:else}
      {#if selectedImages.length > 0}
        <div class="images__bulk" role="region" aria-label="Acciones sobre la selección">
          <span class="images__bulk-count">
            {selectedImages.length}
            {selectedImages.length === 1 ? "seleccionada" : "seleccionadas"}
          </span>
          <div class="images__bulk-actions">
            <Button
              variant="secondary"
              size="sm"
              disabled={selectedImages.length !== 1}
              title={selectedImages.length === 1 ? undefined : "Selecciona una sola imagen"}
              onclick={runSelection}
            >
              Ejecutar
            </Button>
            <Button
              variant="danger"
              size="sm"
              onclick={() => requestDelete(selectedImages)}
            >
              Eliminar
            </Button>
            <Button variant="ghost" size="sm" onclick={clearSelection}>Limpiar</Button>
          </div>
        </div>
      {/if}

      <div class="images__table">
        <div class="images__head">
          <span class="images__head-select">
            <input
              bind:this={selectAllEl}
              class="images__checkbox"
              type="checkbox"
              aria-label="Seleccionar las imágenes filtradas"
              checked={allSelected}
              onchange={(event) => toggleAll(event.currentTarget.checked)}
            />
          </span>
          <span>Repositorio:Etiqueta</span>
          <span class="images__head-id">ID</span>
          <span class="images__head-size">Tamaño</span>
          <span class="images__head-created">Creada</span>
          <span>En uso</span>
          <span class="images__head-actions">
            <span class="sr-only">Acciones</span>
          </span>
        </div>

        <div class="images__list">
          <VirtualList items={filtered} rowHeight={ROW_HEIGHT} label="Imágenes">
            {#snippet row(image)}
              <ImageRow
                {image}
                selected={selected.has(image.id)}
                onselect={() => toggle(image.id)}
                onopen={openImage}
                oninspect={inspectImage}
                onhistory={historyImage}
                onrun={openRun}
                oncopy={copyImageId}
                ondelete={(target) => requestDelete([target])}
                onopenmenu={openContext}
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
    label={`Acciones de ${imageReference(target.image)}`}
    onclose={() => (contextMenu = null)}
  >
    <MenuItem onclick={() => inspectImage(target.image)}>
      {#snippet icon()}
        <Eye class="icon icon--sm" />
      {/snippet}
      Inspeccionar
    </MenuItem>
    <MenuItem onclick={() => historyImage(target.image)}>
      {#snippet icon()}
        <History class="icon icon--sm" />
      {/snippet}
      Historial
    </MenuItem>
    <MenuItem separator />
    <MenuItem onclick={() => openRun(target.image)}>
      {#snippet icon()}
        <Play class="icon icon--sm" />
      {/snippet}
      Ejecutar
    </MenuItem>
    <MenuItem onclick={() => copyImageId(target.image)}>
      {#snippet icon()}
        <Copy class="icon icon--sm" />
      {/snippet}
      Copiar ID
    </MenuItem>
    <MenuItem separator />
    <MenuItem destructive onclick={() => requestDelete([target.image])}>
      {#snippet icon()}
        <Trash2 class="icon icon--sm" />
      {/snippet}
      Eliminar
    </MenuItem>
  </ContextMenu>
{/if}

<PullImageDialog
  bind:open={pullOpen}
  onclose={() => (pullOpen = false)}
  onpulled={() => void resources.refresh("images")}
/>

{#if runReference}
  <RunImageDialog
    bind:open={runOpen}
    image={runReference}
    onclose={() => (runOpen = false)}
    oncreated={handleContainerCreated}
  />
{/if}

<ImageDeleteDialog
  bind:open={deleteOpen}
  images={deleteTargets ?? []}
  onremoved={handleRemoved}
  onclose={() => {
    deleteOpen = false;
    deleteTargets = null;
  }}
/>

<PruneImagesDialog
  bind:open={pruneOpen}
  mode={pruneMode}
  onclose={() => (pruneOpen = false)}
/>

<style>
  .images {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-top: var(--space-5);
    min-width: 0;
  }

  .images__panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .images__count {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  .images__bulk {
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

  .images__bulk-count {
    color: var(--color-text);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .images__bulk-actions {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    flex-wrap: wrap;
  }

  .images__table {
    --images-columns: var(--space-8) minmax(0, 2.4fr) minmax(0, 0.9fr)
      calc(var(--space-12) * 1.2) calc(var(--space-12) * 1.6) minmax(0, 1.1fr)
      calc(var(--icon-button-size) * 3);

    display: flex;
    flex-direction: column;
    height: calc(var(--layout-row-height) * 12);
    min-width: 0;
    overflow: hidden;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .images__head {
    display: grid;
    grid-template-columns: var(--images-columns);
    align-items: center;
    gap: var(--space-3);
    flex: none;
    height: var(--control-height-lg);
    padding: 0 var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    background: var(--color-surface-2);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .images__head > span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .images__head-select,
  .images__head-actions {
    display: flex;
    align-items: center;
    overflow: visible;
  }

  .images__head-select {
    justify-content: center;
  }

  .images__head-actions {
    justify-content: flex-end;
  }

  .images__head-size {
    text-align: right;
  }

  .images__checkbox {
    width: var(--icon-size-md);
    height: var(--icon-size-md);
    margin: 0;
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .images__list {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  /* Cortes alineados con las media queries de ImageRow. */
  @media (max-width: 1099px) {
    .images__table {
      --images-columns: var(--space-8) minmax(0, 2.6fr) minmax(0, 0.9fr)
        calc(var(--space-12) * 1.2) minmax(0, 1.1fr) calc(var(--icon-button-size) * 3);
    }

    .images__head-created {
      display: none;
    }
  }

  @media (max-width: 899px) {
    .images__table {
      --images-columns: var(--space-8) minmax(0, 2.8fr) calc(var(--space-12) * 1.2)
        minmax(0, 1.1fr) calc(var(--icon-button-size) * 3);
    }

    .images__head-id {
      display: none;
    }
  }
</style>

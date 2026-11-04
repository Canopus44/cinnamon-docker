<script lang="ts">
  import { untrack } from "svelte";
  import { ArrowLeft, Copy, Download, Play, Trash2 } from "lucide-svelte";
  import {
    imageHistory,
    imageInspect,
    imageRemove,
    imageUsage,
    normalizeError,
  } from "../api/client";
  import type { AppError, ImageHistoryDto, JsonValue } from "../api/types";
  import Button from "../components/Button.svelte";
  import Checkbox from "../components/Checkbox.svelte";
  import Dialog from "../components/Dialog.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import Menu from "../components/Menu.svelte";
  import MenuItem from "../components/MenuItem.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SearchField from "../components/SearchField.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import Tabs from "../components/Tabs.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import { takeImageTab, type ImageDetailTab } from "./images/detailTab";
  import {
    formatImageCreated,
    formatImageSize,
    imageReference,
    pullReference,
    shortImageId,
  } from "./images/format";
  import JsonTree from "./images/JsonTree.svelte";
  import PullImageDialog from "./images/PullImageDialog.svelte";
  import RunImageDialog from "./images/RunImageDialog.svelte";
  import { copyText } from "./volumes/clipboard";

  const tabs = [
    { id: "inspect", label: "Inspeccionar" },
    { id: "history", label: "Historial" },
  ];

  let tab = $state<ImageDetailTab>("inspect");
  let tabFor = $state<string | null>(null);
  let requestedFor = $state<string | null>(null);

  let inspect = $state<JsonValue | null>(null);
  let inspectLoading = $state(false);
  let inspectError = $state<AppError | null>(null);
  let inspectRequest = 0;
  let jsonQuery = $state("");

  let history = $state<ImageHistoryDto[]>([]);
  let historyLoading = $state(false);
  let historyError = $state<AppError | null>(null);
  let historyRequest = 0;

  let usedBy = $state<string[]>([]);
  let usageLoading = $state(false);
  let usageError = $state<AppError | null>(null);
  let usageRequest = 0;

  let runOpen = $state(false);
  let pullOpen = $state(false);
  let deleteOpen = $state(false);
  let deleteForce = $state(false);
  let deleteBusy = $state(false);
  let deleteError = $state<AppError | null>(null);

  const id = $derived(router.route.id ?? "");
  const image = $derived(resources.images.find((item) => item.id === id) ?? null);
  const resolving = $derived(
    !image && (resources.loading.images || requestedFor !== id),
  );
  const reference = $derived(image ? imageReference(image) : "Imagen");
  const tag = $derived(image ? pullReference(image) : null);
  const subtitle = $derived(
    image
      ? `${shortImageId(image.id)} - ${formatImageSize(image.size)} - ${formatImageCreated(image.created)}`
      : "",
  );
  const missingMessage = $derived(
    resources.errors.images?.message ?? "La imagen ya no está disponible en el daemon.",
  );

  function containerHref(name: string): string | null {
    const match = resources.containers.find((item) => item.name === name);
    return match ? router.hashFor({ section: "containers", id: match.id, tab: "logs" }) : null;
  }

  async function loadInspect(imageId: string): Promise<void> {
    const current = ++inspectRequest;
    inspectLoading = true;
    inspectError = null;

    try {
      const result = await imageInspect(imageId);
      if (current !== inspectRequest) return;
      inspect = result;
    } catch (caught) {
      if (current !== inspectRequest) return;
      inspect = null;
      inspectError = normalizeError(caught);
    } finally {
      if (current === inspectRequest) inspectLoading = false;
    }
  }

  async function loadHistory(imageId: string): Promise<void> {
    const current = ++historyRequest;
    historyLoading = true;
    historyError = null;

    try {
      const result = await imageHistory(imageId);
      if (current !== historyRequest) return;
      history = result;
    } catch (caught) {
      if (current !== historyRequest) return;
      history = [];
      historyError = normalizeError(caught);
    } finally {
      if (current === historyRequest) historyLoading = false;
    }
  }

  async function loadUsage(imageId: string): Promise<void> {
    const current = ++usageRequest;
    usageLoading = true;
    usageError = null;

    try {
      const result = await imageUsage(imageId);
      if (current !== usageRequest) return;
      usedBy = result;
    } catch (caught) {
      if (current !== usageRequest) return;
      usedBy = [];
      usageError = normalizeError(caught);
    } finally {
      if (current === usageRequest) usageLoading = false;
    }
  }

  $effect(() => {
    const imageId = router.route.id;
    if (!imageId || !daemon.isRunning) return;

    const present = resources.images.some((item) => item.id === imageId);
    if (!present && untrack(() => requestedFor) !== imageId) {
      requestedFor = imageId;
      void resources.loadImages();
    }
  });

  $effect(() => {
    const imageId = router.route.id;
    if (!imageId || !daemon.isRunning) return;

    if (untrack(() => tabFor) !== imageId) {
      tabFor = imageId;
      tab = takeImageTab(imageId) ?? "inspect";
      jsonQuery = "";
    }

    void loadInspect(imageId);
    void loadHistory(imageId);
    void loadUsage(imageId);
    if (untrack(() => resources.containers.length === 0)) void resources.loadContainers();
  });

  $effect(() => {
    if (!deleteOpen) return;
    deleteForce = false;
    deleteError = null;
    deleteBusy = false;
  });

  function backToList(): void {
    router.navigate("#/images");
    void resources.refresh("images");
  }

  function changeTab(value: string): void {
    if (value === "inspect" || value === "history") tab = value;
  }

  async function copyJson(): Promise<void> {
    if (!inspect) return;
    await copyText(JSON.stringify(inspect, null, 2), "JSON copiado");
  }

  async function confirmDelete(): Promise<void> {
    if (!image || deleteBusy) return;
    if (usedBy.length > 0 && !deleteForce) return;

    deleteBusy = true;
    deleteError = null;

    try {
      await imageRemove(image.id, deleteForce);
      deleteOpen = false;
      toasts.push({ kind: "success", title: "Imagen eliminada", message: reference });
      router.navigate("#/images");
      await resources.refresh("images");
    } catch (caught) {
      deleteError = normalizeError(caught);
    } finally {
      deleteBusy = false;
    }
  }

  function handleCreated(containerId: string): void {
    runOpen = false;
    void resources.refresh("containers");
    router.navigate(`#/containers/${encodeURIComponent(containerId)}/logs`);
    toasts.push({ kind: "success", title: "Contenedor creado" });
  }

  function handlePulled(pulled: string): void {
    void resources.refresh("images");
    toasts.push({ kind: "success", title: "Imagen descargada", message: pulled });
  }
</script>

{#if !daemon.isRunning && daemon.status !== null}
  <DaemonOffScreen />
{:else}
  <PageHeader
    title={reference}
    subtitle={subtitle}
    breadcrumb={[{ label: "Imágenes", href: "#/images" }, { label: reference }]}
  >
    {#snippet actions()}
      <Button size="sm" variant="secondary" onclick={() => router.back()}>
        {#snippet icon()}
          <ArrowLeft class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Volver
      </Button>

      <Button
        size="sm"
        variant="secondary"
        disabled={!tag}
        title={tag ? undefined : "La imagen no tiene etiqueta"}
        onclick={() => (pullOpen = true)}
      >
        {#snippet icon()}
          <Download class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Descargar de nuevo
      </Button>

      <Button
        size="sm"
        variant="primary"
        disabled={!tag}
        title={tag ? undefined : "La imagen no tiene etiqueta"}
        onclick={() => (runOpen = true)}
      >
        {#snippet icon()}
          <Play class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Ejecutar
      </Button>

      <Button
        size="sm"
        variant="danger"
        disabled={!image}
        onclick={() => (deleteOpen = true)}
      >
        {#snippet icon()}
          <Trash2 class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Eliminar
      </Button>

      <Menu label="Acciones de la imagen" align="end">
        <MenuItem onclick={() => void copyText(id, "ID copiado")}>
          {#snippet icon()}
            <Copy class="icon icon--sm" />
          {/snippet}
          Copiar ID
        </MenuItem>
      </Menu>
    {/snippet}
  </PageHeader>

  {#if !image}
    {#if resolving || daemon.status === null}
      <div class="panel">
        <Skeleton rows={5} />
      </div>
    {:else}
      <div class="panel">
        <ErrorState title="No se encontró la imagen" message={missingMessage}>
          {#snippet action()}
            <Button variant="secondary" onclick={backToList}>Volver a imágenes</Button>
          {/snippet}
        </ErrorState>
      </div>
    {/if}
  {:else}
    <div class="image">
      <section class="card" aria-labelledby="image-usage">
        <h2 class="card__title" id="image-usage">En uso por</h2>

        {#if usageLoading}
          <p class="card__muted">Comprobando uso...</p>
        {:else if usageError}
          <p class="card__error" role="alert">
            No se pudo comprobar el uso: {usageError.message}
          </p>
        {:else if usedBy.length === 0}
          <p class="card__muted">No está en uso.</p>
        {:else}
          <ul class="containers">
            {#each usedBy as container (container)}
              {@const href = containerHref(container)}
              <li>
                {#if href}
                  <a class="mono" {href}>{container}</a>
                {:else}
                  <span class="mono">{container}</span>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
      </section>

      <Tabs label="Detalle de la imagen" {tabs} value={tab} onchange={changeTab}>
        {#snippet panel(activeTab)}
          {#if activeTab === "inspect"}
            <div class="card">
              <div class="card__head">
                <h2 class="card__title">Inspeccionar</h2>

                <div class="card__tools">
                  <div class="card__search">
                    <SearchField
                      bind:value={jsonQuery}
                      label="Buscar en el JSON"
                      placeholder="Buscar en el JSON"
                    />
                  </div>

                  <Button
                    size="sm"
                    variant="secondary"
                    disabled={!inspect}
                    onclick={() => void copyJson()}
                  >
                    {#snippet icon()}
                      <Copy class="icon icon--sm" aria-hidden="true" />
                    {/snippet}
                    Copiar JSON
                  </Button>
                </div>
              </div>

              {#if inspectLoading && !inspect}
                <Skeleton rows={6} />
              {:else if inspectError}
                <ErrorState
                  title="No se pudo inspeccionar la imagen"
                  message={inspectError.message}
                  details={inspectError.detail ?? undefined}
                >
                  {#snippet action()}
                    <Button variant="secondary" onclick={() => void loadInspect(image.id)}>
                      Reintentar
                    </Button>
                  {/snippet}
                </ErrorState>
              {:else if inspect}
                <div class="json">
                  <JsonTree value={inspect} query={jsonQuery} />
                </div>
              {:else}
                <p class="card__muted">Sin datos de inspección.</p>
              {/if}
            </div>
          {:else}
            <div class="card">
              <h2 class="card__title">Historial</h2>

              {#if historyLoading && history.length === 0}
                <Skeleton rows={6} />
              {:else if historyError}
                <ErrorState
                  title="No se pudo cargar el historial"
                  message={historyError.message}
                  details={historyError.detail ?? undefined}
                >
                  {#snippet action()}
                    <Button variant="secondary" onclick={() => void loadHistory(image.id)}>
                      Reintentar
                    </Button>
                  {/snippet}
                </ErrorState>
              {:else if history.length === 0}
                <p class="card__muted">Sin datos de historial.</p>
              {:else}
                <div class="table-wrap">
                  <table class="layers">
                    <thead>
                      <tr>
                        <th scope="col">Capa</th>
                        <th scope="col">Creada</th>
                        <th scope="col" class="layers__num">Tamaño</th>
                        <th scope="col">Comando</th>
                      </tr>
                    </thead>
                    <tbody>
                      {#each history as entry, index (`${entry.id}-${index}`)}
                        <tr>
                          <td class="mono">{shortImageId(entry.id)}</td>
                          <td>{formatImageCreated(entry.created)}</td>
                          <td class="num layers__num">{formatImageSize(entry.size)}</td>
                          <td class="layers__command">
                            <span class="mono truncate" title={entry.createdBy}>
                              {entry.createdBy || "Sin datos"}
                            </span>
                          </td>
                        </tr>
                      {/each}
                    </tbody>
                  </table>
                </div>
              {/if}
            </div>
          {/if}
        {/snippet}
      </Tabs>
    </div>

    <RunImageDialog
      bind:open={runOpen}
      image={tag ?? ""}
      oncreated={handleCreated}
    />

    <PullImageDialog
      bind:open={pullOpen}
      initialReference={tag ?? ""}
      onpulled={handlePulled}
    />

    <Dialog
      bind:open={deleteOpen}
      title="Eliminar imagen"
      description="La imagen se eliminará del daemon de Docker."
      busy={deleteBusy}
    >
      <div class="delete">
        <p class="delete__warning">Esta acción no se puede deshacer.</p>

        <p class="delete__ref">
          <span class="mono truncate" title={reference}>{reference}</span>
          <span class="delete__id mono">{shortImageId(image.id)}</span>
        </p>

        {#if usedBy.length > 0}
          <div class="delete__usage">
            <p>Contenedores que usan la imagen:</p>
            <ul>
              {#each usedBy as container (container)}
                <li class="mono">{container}</li>
              {/each}
            </ul>
          </div>

          <Checkbox
            bind:checked={deleteForce}
            label="Forzar eliminación"
            description="Elimina aunque un contenedor esté usando la imagen."
            disabled={deleteBusy}
          />
        {/if}

        {#if deleteError}
          <p class="card__error" role="alert">{deleteError.message}</p>
        {/if}
      </div>

      {#snippet actions()}
        <Button variant="secondary" disabled={deleteBusy} onclick={() => (deleteOpen = false)}>
          Cancelar
        </Button>
        <Button
          variant="danger"
          loading={deleteBusy}
          disabled={usedBy.length > 0 && !deleteForce}
          title={usedBy.length > 0 && !deleteForce
            ? "Marca Forzar eliminación para continuar"
            : undefined}
          onclick={() => void confirmDelete()}
        >
          Eliminar
        </Button>
      {/snippet}
    </Dialog>
  {/if}
{/if}

<style>
  .image {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-top: var(--space-5);
    min-width: 0;
  }

  .panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .card__head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--control-gap);
    flex-wrap: wrap;
  }

  .card__tools {
    display: flex;
    align-items: flex-end;
    gap: var(--control-gap);
    flex-wrap: wrap;
  }

  .card__search {
    width: var(--layout-panel-width);
    max-width: 100%;
  }

  .card__title {
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
  }

  .card__muted {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .card__error {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .containers {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    font-size: var(--text-sm);
    list-style: none;
  }

  .containers a {
    color: var(--color-info-ink);
  }

  .containers a:hover {
    text-decoration: underline;
  }

  .json {
    max-height: calc(var(--layout-row-height) * 10);
    overflow: auto;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
  }

  .table-wrap {
    min-width: 0;
    overflow-x: auto;
  }

  .layers {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }

  .layers th {
    padding: var(--space-1) var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    text-align: left;
    white-space: nowrap;
  }

  .layers td {
    padding: var(--space-1) var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    overflow-wrap: anywhere;
  }

  .layers tr:last-child td {
    border-bottom: 0;
  }

  .layers__num {
    text-align: right;
    white-space: nowrap;
  }

  .layers__command {
    max-width: var(--layout-panel-width);
  }

  .delete {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .delete__warning {
    color: var(--color-danger-ink);
  }

  .delete__ref {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    min-width: 0;
  }

  .delete__id {
    flex: none;
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .delete__usage {
    color: var(--color-text-muted);
  }

  .delete__usage ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: var(--space-1) 0 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
    font-size: var(--text-xs);
    list-style: none;
  }
</style>

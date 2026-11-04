<script lang="ts">
  import { untrack } from "svelte";
  import { ArrowLeft, Copy, Trash2 } from "lucide-svelte";
  import { normalizeError, volumeInspect, volumeUsage } from "../api/client";
  import type { AppError, JsonValue } from "../api/types";
  import Button from "../components/Button.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import IconButton from "../components/IconButton.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import Tabs from "../components/Tabs.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { formatBytes, formatDateTime } from "../utils/format";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import { copyText } from "./volumes/clipboard";
  import JsonTree from "./volumes/JsonTree.svelte";
  import VolumeDeleteDialog from "./volumes/VolumeDeleteDialog.svelte";

  const tabs = [
    { id: "inspect", label: "Inspeccionar" },
    { id: "labels", label: "Etiquetas" },
  ];

  let tab = $state("inspect");
  let inspect = $state<JsonValue | null>(null);
  let inspectLoading = $state(false);
  let inspectError = $state<AppError | null>(null);
  let usedBy = $state<string[]>([]);
  let usageLoading = $state(false);
  let usageError = $state<AppError | null>(null);
  let deleteOpen = $state(false);
  let inspectRequest = 0;
  let usageRequest = 0;

  const name = $derived(router.route.id ?? "");
  const dto = $derived(resources.volumes.find((volume) => volume.name === name) ?? null);

  const errorTitle = $derived(
    inspectError?.code === "notFound" ? "El volumen no existe" : "No se pudo abrir el volumen",
  );

  function textField(source: JsonValue | null, key: string): string | null {
    if (!source || typeof source !== "object" || Array.isArray(source)) return null;
    const value = source[key];
    return typeof value === "string" ? value : null;
  }

  function inspectLabels(source: JsonValue | null): [string, string][] {
    if (!source || typeof source !== "object" || Array.isArray(source)) return [];
    const labels = source["Labels"];
    if (!labels || typeof labels !== "object" || Array.isArray(labels)) return [];
    return Object.entries(labels).filter(
      (entry): entry is [string, string] => typeof entry[1] === "string",
    );
  }

  function containerIdFor(container: string): string | null {
    return resources.containers.find((item) => item.name === container)?.id ?? null;
  }

  const driver = $derived(dto?.driver ?? textField(inspect, "Driver") ?? "-");
  const scope = $derived(dto?.scope ?? textField(inspect, "Scope") ?? "-");
  const mountpoint = $derived(dto?.mountpoint ?? textField(inspect, "Mountpoint") ?? "");
  const created = $derived.by(() => {
    const value = dto?.createdAt ?? textField(inspect, "CreatedAt");
    return value ? formatDateTime(value) : "-";
  });
  const sizeLabel = $derived.by(() =>
    dto && dto.size !== null ? formatBytes(dto.size) : "-",
  );
  const sizeTitle = $derived(
    dto && dto.size !== null ? sizeLabel : "Docker no informa el tamaño",
  );
  const refCountLabel = $derived.by(() =>
    dto && dto.refCount !== null ? String(dto.refCount) : "-",
  );
  const labels = $derived.by<[string, string][]>(() => {
    if (inspect) return inspectLabels(inspect);
    return dto ? Object.entries(dto.labels) : [];
  });

  async function load(volumeName: string): Promise<void> {
    const current = ++inspectRequest;
    inspectLoading = true;
    inspectError = null;

    try {
      const result = await volumeInspect(volumeName);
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

  async function loadUsage(volumeName: string): Promise<void> {
    const current = ++usageRequest;
    usageLoading = true;
    usageError = null;

    try {
      const result = await volumeUsage(volumeName);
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
    const volumeName = router.route.id;
    if (!volumeName || !daemon.isRunning) return;

    void load(volumeName);
    void loadUsage(volumeName);
    if (untrack(() => resources.containers.length === 0)) void resources.loadContainers();
  });

  async function copyJson(): Promise<void> {
    if (!inspect) return;
    await copyText(JSON.stringify(inspect, null, 2), "JSON copiado");
  }

  function backToList(): void {
    router.navigate("#/volumes");
    void resources.refresh("volumes");
  }
</script>

{#if !daemon.isRunning && daemon.status !== null}
  <DaemonOffScreen />
{:else}
  <PageHeader
    title={name || "Volumen"}
    breadcrumb={[{ label: "Volúmenes", href: "#/volumes" }, { label: name || "Volumen" }]}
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
        disabled={!name}
        onclick={() => void copyText(name, "Nombre copiado")}
      >
        {#snippet icon()}
          <Copy class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Copiar nombre
      </Button>

      <Button
        size="sm"
        variant="secondary"
        disabled={!mountpoint}
        onclick={() => void copyText(mountpoint, "Punto de montaje copiado")}
      >
        {#snippet icon()}
          <Copy class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Copiar punto de montaje
      </Button>

      <Button size="sm" variant="danger" disabled={!name} onclick={() => (deleteOpen = true)}>
        {#snippet icon()}
          <Trash2 class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Eliminar
      </Button>
    {/snippet}
  </PageHeader>

  {#if (inspectLoading && !inspect) || daemon.status === null}
    <div class="volume__panel">
      <Skeleton rows={5} />
    </div>
  {:else if inspectError}
    <ErrorState
      title={errorTitle}
      message={inspectError.message}
      details={inspectError.detail ?? undefined}
    >
      {#snippet action()}
        <div class="volume__error-actions">
          <Button variant="secondary" onclick={() => void load(name)}>Reintentar</Button>
          <Button variant="ghost" onclick={backToList}>Volver a volúmenes</Button>
        </div>
      {/snippet}
    </ErrorState>
  {:else}
    <div class="volume">
      <section class="card" aria-labelledby="volume-general">
        <h2 class="card__title" id="volume-general">General</h2>

        <dl class="facts">
          <div>
            <dt>Driver</dt>
            <dd class="mono">{driver}</dd>
          </div>
          <div>
            <dt>Scope</dt>
            <dd class="mono">{scope}</dd>
          </div>
          <div>
            <dt>Creado</dt>
            <dd>{created}</dd>
          </div>
          <div>
            <dt>Tamaño</dt>
            <dd class="num" title={sizeTitle}>{sizeLabel}</dd>
          </div>
          <div>
            <dt>En uso</dt>
            <dd class="num" title="Contenedores que usan el volumen">{refCountLabel}</dd>
          </div>
          <div class="facts__wide">
            <dt>Punto de montaje</dt>
            <dd class="facts__mount">
              <span class="mono">{mountpoint || "Sin datos"}</span>
              {#if mountpoint}
                <IconButton
                  label="Copiar punto de montaje"
                  title="Copiar punto de montaje"
                  onclick={() => void copyText(mountpoint, "Punto de montaje copiado")}
                >
                  <Copy class="icon icon--sm" aria-hidden="true" />
                </IconButton>
              {/if}
            </dd>
          </div>
        </dl>
      </section>

      <section class="card" aria-labelledby="volume-usage">
        <h2 class="card__title" id="volume-usage">En uso por</h2>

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
              {@const id = containerIdFor(container)}
              <li>
                {#if id}
                  <a
                    class="mono"
                    href={router.hashFor({ section: "containers", id, tab: "logs" })}
                  >
                    {container}
                  </a>
                {:else}
                  <span class="mono">{container}</span>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
      </section>

      <Tabs label="Detalle del volumen" {tabs} bind:value={tab}>
        {#snippet panel(id)}
          {#if id === "inspect"}
            <div class="card">
              <div class="card__head">
                <h2 class="card__title">Inspeccionar</h2>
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

              {#if inspect}
                <div class="json">
                  <JsonTree value={inspect} />
                </div>
              {:else}
                <p class="card__muted">Sin datos de inspección.</p>
              {/if}
            </div>
          {:else}
            <div class="card">
              <h2 class="card__title">Etiquetas</h2>

              {#if labels.length === 0}
                <p class="card__muted">Este volumen no tiene etiquetas.</p>
              {:else}
                <table class="labels">
                  <thead>
                    <tr>
                      <th scope="col">Clave</th>
                      <th scope="col">Valor</th>
                    </tr>
                  </thead>
                  <tbody>
                    {#each labels as [key, value] (key)}
                      <tr>
                        <td class="mono">{key}</td>
                        <td class="mono">{value || "-"}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              {/if}
            </div>
          {/if}
        {/snippet}
      </Tabs>
    </div>
  {/if}
{/if}

<VolumeDeleteDialog
  bind:open={deleteOpen}
  name={name || null}
  refCount={dto?.refCount ?? null}
  onremoved={backToList}
/>

<style>
  .volume {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-top: var(--space-5);
    min-width: 0;
  }

  .volume__panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .volume__error-actions {
    display: flex;
    gap: var(--control-gap);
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
    align-items: center;
    justify-content: space-between;
    gap: var(--control-gap);
    flex-wrap: wrap;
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

  .facts {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
  }

  .facts > div {
    display: contents;
  }

  .facts dt {
    color: var(--color-text-subtle);
  }

  .facts dd {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .facts__mount {
    display: flex;
    align-items: center;
    gap: var(--space-1);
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

  .labels {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }

  .labels th {
    padding: var(--space-1) var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    text-align: left;
  }

  .labels td {
    padding: var(--space-1) var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    overflow-wrap: anywhere;
  }

  .labels tr:last-child td {
    border-bottom: 0;
  }
</style>

<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { ArrowLeft, Copy, Plus, Trash2 } from "lucide-svelte";
  import { networkDisconnect, networkInspect, networkRemove, normalizeError } from "../api/client";
  import type { AppError, NetworkContainerDto, NetworkDetailDto } from "../api/types";
  import Button from "../components/Button.svelte";
  import Checkbox from "../components/Checkbox.svelte";
  import Dialog from "../components/Dialog.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import { formatDateTime } from "../utils/format";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import ConnectContainerDialog from "./networks/ConnectContainerDialog.svelte";
  import { copyText } from "./volumes/clipboard";

  const name = $derived(router.route.id ?? "");

  let detail = $state<NetworkDetailDto | null>(null);
  let loading = $state(false);
  let error = $state<AppError | null>(null);
  let request = 0;
  let routeGeneration = 0;
  let lastRouteName: string | null = null;

  let connectOpen = $state(false);
  let connectFor = "";

  let deleteOpen = $state(false);
  let deleteBusy = $state(false);
  let deleteError = $state<AppError | null>(null);

  let disconnectOpen = $state(false);
  let disconnectTarget = $state<NetworkContainerDto | null>(null);
  let disconnectForce = $state(false);
  let disconnectBusy = $state(false);
  let disconnectError = $state<AppError | null>(null);

  const network = $derived(detail?.network ?? null);
  const notFound = $derived(error?.code === "notFound");
  const errorTitle = $derived(
    notFound ? "La red no existe" : "No se pudo abrir la red",
  );
  const connectedIds = $derived(
    detail ? detail.containers.map((container) => container.id) : [],
  );
  const labels = $derived.by<[string, string][]>(() =>
    detail
      ? Object.entries(detail.network.labels).sort(([left], [right]) =>
          left.localeCompare(right, "es"),
        )
      : [],
  );
  const createdLabel = $derived(
    network?.created ? formatDateTime(network.created) : "-",
  );
  const subnetsLabel = $derived(
    network && network.subnets.length > 0 ? network.subnets.join(", ") : "Sin subred",
  );
  const gatewaysLabel = $derived(
    network && network.gateways.length > 0 ? network.gateways.join(", ") : "Sin gateway",
  );
  const disconnectDescription = $derived(
    disconnectTarget ? `${disconnectTarget.name || disconnectTarget.id} se desconectará de ${name}.` : "",
  );

  function yesNo(value: boolean | null): string {
    if (value === null) return "Sin datos";
    return value ? "Sí" : "No";
  }

  function containerHref(container: NetworkContainerDto): string | null {
    const match = resources.containers.find(
      (item) => item.id === container.id || item.name === container.name,
    );
    return match
      ? router.hashFor({ section: "containers", id: match.id, tab: "logs" })
      : null;
  }

  async function load(networkName: string): Promise<void> {
    if (!networkName || networkName !== name) return;
    const current = ++request;
    loading = true;
    error = null;

    try {
      const result = await networkInspect(networkName);
      if (current !== request || networkName !== name) return;
      detail = result;
    } catch (caught) {
      if (current !== request || networkName !== name) return;
      detail = null;
      error = normalizeError(caught);
    } finally {
      if (current === request && networkName === name) loading = false;
    }
  }

  async function refreshAfterChange(networkName: string): Promise<void> {
    if (!networkName || networkName !== name) return;
    const generation = routeGeneration;
    await resources.refresh("networks");
    if (generation !== routeGeneration || networkName !== name) return;
    await load(networkName);
  }

  $effect(() => {
    const networkName = router.route.id ?? "";
    if (networkName === lastRouteName) return;
    lastRouteName = networkName;
    routeGeneration += 1;
    request += 1;
    detail = null;
    error = null;
    loading = false;
    connectOpen = false;
    connectFor = "";
    deleteOpen = false;
    deleteBusy = false;
    deleteError = null;
    disconnectOpen = false;
    disconnectTarget = null;
    disconnectForce = false;
    disconnectBusy = false;
    disconnectError = null;
  });

  $effect(() => {
    const networkName = router.route.id;
    if (!networkName || !daemon.isRunning) return;

    void load(networkName);
    if (untrack(() => resources.containers.length === 0)) void resources.loadContainers();
  });

  onDestroy(() => {
    routeGeneration += 1;
    request += 1;
  });

  function backToList(): void {
    router.navigate("#/networks");
    void resources.refresh("networks");
  }

  function openConnect(): void {
    connectFor = name;
    connectOpen = true;
  }

  function openDelete(): void {
    deleteError = null;
    deleteOpen = true;
  }

  async function confirmDelete(): Promise<void> {
    if (!name || deleteBusy) return;
    const networkName = name;
    const generation = routeGeneration;
    deleteBusy = true;
    deleteError = null;

    try {
      await networkRemove(networkName);
      if (generation !== routeGeneration || networkName !== name) return;
      toasts.push({ kind: "success", title: "Red eliminada", message: networkName });
      deleteOpen = false;
      await resources.refresh("networks");
      if (generation !== routeGeneration || networkName !== name) return;
      router.navigate("#/networks");
    } catch (caught) {
      if (generation !== routeGeneration || networkName !== name) return;
      const next = normalizeError(caught);
      const explained =
        next.code === "conflict"
          ? {
              ...next,
              message:
                "No se puede eliminar la red porque tiene contenedores conectados. Desconéctalos antes de eliminarla.",
            }
          : next;
      deleteError = explained;
      toasts.push({
        kind: "error",
        title: "No se pudo eliminar la red",
        message: explained.action ?? explained.message,
      });
    } finally {
      if (generation === routeGeneration) deleteBusy = false;
    }
  }

  function requestDisconnect(container: NetworkContainerDto): void {
    disconnectTarget = container;
    disconnectForce = false;
    disconnectError = null;
    disconnectOpen = true;
  }

  async function confirmDisconnect(): Promise<void> {
    if (!disconnectTarget || !name || disconnectBusy) return;
    const networkName = name;
    const generation = routeGeneration;
    const target = disconnectTarget;
    const containerRef = target.id || target.name;
    disconnectBusy = true;
    disconnectError = null;

    try {
      await networkDisconnect(networkName, containerRef, disconnectForce);
      if (generation !== routeGeneration || networkName !== name) return;
      toasts.push({
        kind: "success",
        title: "Contenedor desconectado",
        message: `${target.name || target.id} se desconectó de ${networkName}.`,
      });
      disconnectOpen = false;
      disconnectTarget = null;
      await refreshAfterChange(networkName);
    } catch (caught) {
      if (generation !== routeGeneration || networkName !== name) return;
      const next = normalizeError(caught);
      disconnectError = next;
      toasts.push({
        kind: "error",
        title: "No se pudo desconectar el contenedor",
        message: next.action ?? next.message,
      });
    } finally {
      if (generation === routeGeneration) disconnectBusy = false;
    }
  }
</script>

{#if !daemon.isRunning && daemon.status !== null}
  <DaemonOffScreen />
{:else}
  <PageHeader
    title={name || "Red"}
    breadcrumb={[{ label: "Redes", href: "#/networks" }, { label: name || "Red" }]}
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

      <Button size="sm" variant="danger" disabled={!name} onclick={openDelete}>
        {#snippet icon()}
          <Trash2 class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Eliminar
      </Button>
    {/snippet}
  </PageHeader>

  {#if (loading && !detail) || daemon.status === null}
    <div class="network__panel">
      <Skeleton rows={5} />
    </div>
  {:else if error}
    <ErrorState
      title={errorTitle}
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <div class="network__error-actions">
          {#if !notFound}
            <Button variant="secondary" onclick={() => void load(name)}>Reintentar</Button>
          {/if}
          <Button variant="ghost" onclick={backToList}>Volver a redes</Button>
        </div>
      {/snippet}
    </ErrorState>
  {:else if detail && network}
    <div class="network">
      <section class="card" aria-labelledby="network-general">
        <h2 class="card__title" id="network-general">General</h2>

        <dl class="facts">
          <div>
            <dt>ID</dt>
            <dd class="mono">{network.id || "-"}</dd>
          </div>
          <div>
            <dt>Driver</dt>
            <dd class="mono">{network.driver || "-"}</dd>
          </div>
          <div>
            <dt>Ámbito</dt>
            <dd class="mono">{network.scope || "-"}</dd>
          </div>
          <div>
            <dt>Creada</dt>
            <dd>{createdLabel}</dd>
          </div>
          <div>
            <dt>IPv4</dt>
            <dd>{yesNo(network.enableIpv4)}</dd>
          </div>
          <div>
            <dt>IPv6</dt>
            <dd>{yesNo(network.enableIpv6)}</dd>
          </div>
          <div>
            <dt>Internal</dt>
            <dd>{yesNo(network.internal)}</dd>
          </div>
          <div>
            <dt>Attachable</dt>
            <dd>{yesNo(network.attachable)}</dd>
          </div>
          <div>
            <dt>Ingress</dt>
            <dd>{yesNo(network.ingress)}</dd>
          </div>
          <div>
            <dt>Subredes</dt>
            <dd class="mono">{subnetsLabel}</dd>
          </div>
          <div>
            <dt>Gateways</dt>
            <dd class="mono">{gatewaysLabel}</dd>
          </div>
        </dl>
      </section>

      <section class="card" aria-labelledby="network-containers">
        <div class="card__head">
          <h2 class="card__title" id="network-containers">Contenedores conectados</h2>
          <Button size="sm" variant="secondary" onclick={openConnect}>
            {#snippet icon()}
              <Plus class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Conectar contenedor
          </Button>
        </div>

        {#if detail.containers.length === 0}
          <p class="card__muted">No hay contenedores conectados a esta red.</p>
        {:else}
          <div class="table-wrap">
            <table class="data-table">
              <thead>
                <tr>
                  <th scope="col">Nombre</th>
                  <th scope="col">IPv4</th>
                  <th scope="col">IPv6</th>
                  <th scope="col" class="data-table__actions">Acciones</th>
                </tr>
              </thead>
              <tbody>
                {#each detail.containers as container (container.id || container.name)}
                  {@const href = containerHref(container)}
                  <tr>
                    <td>
                      {#if href}
                        <a class="mono" {href} title={container.name || container.id}>
                          {container.name || container.id}
                        </a>
                      {:else}
                        <span class="mono">{container.name || container.id}</span>
                      {/if}
                    </td>
                    <td class="mono">{container.ipv4Address || "-"}</td>
                    <td class="mono">{container.ipv6Address || "-"}</td>
                    <td class="data-table__actions">
                      <Button size="sm" variant="secondary" onclick={() => requestDisconnect(container)}>
                        Desconectar
                      </Button>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </section>

      <section class="card" aria-labelledby="network-labels">
        <h2 class="card__title" id="network-labels">Etiquetas</h2>

        {#if labels.length === 0}
          <p class="card__muted">Esta red no tiene etiquetas.</p>
        {:else}
          <div class="table-wrap">
            <table class="data-table">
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
          </div>
        {/if}
      </section>
    </div>
  {/if}
{/if}

<ConnectContainerDialog
  bind:open={connectOpen}
  networkName={name}
  {connectedIds}
  onconnected={() => void refreshAfterChange(connectFor)}
/>

<Dialog
  bind:open={deleteOpen}
  title="Eliminar red"
  description={name || "Red"}
  busy={deleteBusy}
  onclose={() => {
    if (!deleteBusy) deleteError = null;
  }}
>
  <div class="confirm">
    <p class="confirm__warning">Esta acción no se puede deshacer.</p>
    {#if detail && detail.containers.length > 0}
      <p class="confirm__note">
        La red tiene {detail.containers.length}
        {detail.containers.length === 1 ? "contenedor conectado" : "contenedores conectados"}.
        Docker no permite eliminar una red en uso.
      </p>
    {/if}
    {#if deleteError}
      <p class="confirm__error" role="alert">{deleteError.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={deleteBusy} onclick={() => (deleteOpen = false)}>
      Cancelar
    </Button>
    <Button variant="danger" loading={deleteBusy} onclick={() => void confirmDelete()}>
      Eliminar
    </Button>
  {/snippet}
</Dialog>

<Dialog
  bind:open={disconnectOpen}
  title="Desconectar contenedor"
  description={disconnectDescription}
  busy={disconnectBusy}
  onclose={() => {
    if (!disconnectBusy) disconnectTarget = null;
  }}
>
  <div class="confirm">
    <Checkbox
      bind:checked={disconnectForce}
      label="Forzar"
      description="Fuerza la desconexión aunque el contenedor siga en ejecución."
      disabled={disconnectBusy}
    />
    {#if disconnectError}
      <p class="confirm__error" role="alert">{disconnectError.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={disconnectBusy} onclick={() => (disconnectOpen = false)}>
      Cancelar
    </Button>
    <Button variant="danger" loading={disconnectBusy} onclick={() => void confirmDisconnect()}>
      Desconectar
    </Button>
  {/snippet}
</Dialog>

<style>
  .network {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-top: var(--space-5);
    min-width: 0;
  }

  .network__panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .network__error-actions {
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

  .table-wrap {
    min-width: 0;
    overflow-x: auto;
  }

  .data-table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }

  .data-table th {
    padding: var(--space-1) var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    text-align: left;
    white-space: nowrap;
  }

  .data-table td {
    padding: var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    overflow-wrap: anywhere;
  }

  .data-table tr:last-child td {
    border-bottom: 0;
  }

  .data-table a {
    color: var(--color-info-ink);
  }

  .data-table a:hover {
    text-decoration: underline;
  }

  .data-table__actions {
    text-align: right;
    white-space: nowrap;
  }

  .confirm {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .confirm__warning {
    color: var(--color-danger-ink);
  }

  .confirm__note {
    color: var(--color-text-muted);
  }

  .confirm__error {
    color: var(--color-danger-ink);
  }
</style>

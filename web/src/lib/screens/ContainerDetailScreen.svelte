<script lang="ts">
  import { ArrowLeft, Copy, ListTree, Pause, Play, RotateCw, Square, Trash2 } from "lucide-svelte";
  import { onMount } from "svelte";
  import {
    containerPause,
    containerRemove,
    containerRestart,
    containerStart,
    containerStop,
    containerUnpause,
    normalizeError,
  } from "../api/client";
  import type { AppError } from "../api/types";
  import Button from "../components/Button.svelte";
  import Checkbox from "../components/Checkbox.svelte";
  import Dialog from "../components/Dialog.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import IconButton from "../components/IconButton.svelte";
  import Menu from "../components/Menu.svelte";
  import MenuItem from "../components/MenuItem.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import StatusBadge, { type DockerStatus } from "../components/StatusBadge.svelte";
  import Tabs, { type TabItem } from "../components/Tabs.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import { formatDateTime } from "../utils/format";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";
  import InspectTab from "./containers/detail/InspectTab.svelte";
  import LogsTab from "./containers/detail/LogsTab.svelte";
  import StatsTab from "./containers/detail/StatsTab.svelte";
  import SummaryTab from "./containers/detail/SummaryTab.svelte";
  import TerminalTab from "./containers/detail/TerminalTab.svelte";

  type ActionKind = "start" | "stop" | "restart" | "pause" | "unpause";

  const actions: Record<ActionKind, (id: string) => Promise<void>> = {
    start: containerStart,
    stop: containerStop,
    restart: containerRestart,
    pause: containerPause,
    unpause: containerUnpause,
  };

  const actionMessages: Record<ActionKind, string> = {
    start: "Contenedor iniciado",
    stop: "Contenedor detenido",
    restart: "Contenedor reiniciado",
    pause: "Contenedor pausado",
    unpause: "Contenedor reanudado",
  };

  const tabs: TabItem[] = [
    { id: "resumen", label: "Resumen" },
    { id: "logs", label: "Logs" },
    { id: "inspect", label: "Inspect" },
    { id: "terminal", label: "Terminal" },
    { id: "stats", label: "Stats" },
  ];

  const tabIds = tabs.map((tab) => tab.id);
  const dockerStatuses: readonly DockerStatus[] = [
    "running",
    "exited",
    "paused",
    "restarting",
    "created",
    "dead",
    "removing",
  ];

  let pending = $state<ActionKind | null>(null);
  let deleteOpen = $state(false);
  let removeVolumes = $state(false);
  let deleting = $state(false);

  const id = $derived(router.route.id ?? "");
  const container = $derived(
    resources.containers.find((item) => item.id === id || item.id.startsWith(id)) ?? null,
  );
  const activeTab = $derived(tabIds.includes(router.route.tab ?? "") ? router.route.tab ?? "logs" : "logs");
  const status = $derived(
    container && dockerStatuses.includes(container.state as DockerStatus)
      ? (container.state as DockerStatus)
      : "created",
  );
  const title = $derived(container?.name ?? "Contenedor");
  const deleteMessage = $derived(
    container?.state === "running"
      ? "El contenedor se detendrá antes de eliminarse. Esta acción no se puede deshacer."
      : "Esta acción no se puede deshacer.",
  );

  function shortId(value: string): string {
    return value.length > 12 ? value.slice(0, 12) : value;
  }

  function goToTab(tab: string): void {
    router.navigate(`#/containers/${encodeURIComponent(id)}/${encodeURIComponent(tab)}`);
  }

  async function perform(kind: ActionKind): Promise<void> {
    if (!container || pending !== null) return;

    pending = kind;
    try {
      await actions[kind](container.id);
      toasts.push({ kind: "success", title: actionMessages[kind] });
    } catch (caught) {
      const error = normalizeError(caught);
      toasts.push({
        kind: "error",
        title: error.message,
        message: error.detail ?? undefined,
      });
    } finally {
      pending = null;
      await resources.loadContainers();
    }
  }

  async function removeContainer(): Promise<void> {
    if (!container || deleting) return;

    deleting = true;
    try {
      if (container.state === "running" || container.state === "restarting") {
        await containerStop(container.id);
      } else if (container.state === "paused") {
        await containerUnpause(container.id);
        await containerStop(container.id);
      }

      await containerRemove(container.id, removeVolumes);
      deleteOpen = false;
      toasts.push({
        kind: "success",
        title: "Contenedor eliminado",
        message: container.name,
      });
      router.navigate("#/containers");
    } catch (caught) {
      const error: AppError = normalizeError(caught);
      toasts.push({
        kind: "error",
        title: error.message,
        message: error.detail ?? undefined,
        action: { label: "Reintentar", onclick: () => void removeContainer() },
      });
    } finally {
      deleting = false;
    }
  }

  async function copyId(): Promise<void> {
    if (!container) return;

    try {
      await navigator.clipboard.writeText(container.id);
      toasts.push({ kind: "success", title: "ID copiado" });
    } catch {
      toasts.push({ kind: "error", title: "No se pudo copiar el ID" });
    }
  }

  onMount(() => {
    if (daemon.isRunning && resources.containers.length === 0 && !resources.loading.containers) {
      void resources.loadContainers();
    }
  });
</script>

{#if !daemon.isRunning && daemon.status !== null}
  <DaemonOffScreen />
{:else}
  <PageHeader
    {title}
    subtitle={container?.image}
    breadcrumb={[{ label: "Contenedores", href: "#/containers" }, { label: title }]}
  >
    {#snippet actions()}
      <Button size="sm" variant="secondary" onclick={() => router.navigate("#/containers")}>
        {#snippet icon()}
          <ArrowLeft class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Volver
      </Button>

      {#if container}
        {#if container.state === "running"}
          <Button
            size="sm"
            variant="secondary"
            disabled={pending !== null}
            loading={pending === "stop"}
            onclick={() => void perform("stop")}
          >
            {#snippet icon()}
              <Square class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Detener
          </Button>
          <Button
            size="sm"
            variant="secondary"
            disabled={pending !== null}
            loading={pending === "restart"}
            onclick={() => void perform("restart")}
          >
            {#snippet icon()}
              <RotateCw class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Reiniciar
          </Button>
          <Button
            size="sm"
            variant="secondary"
            disabled={pending !== null}
            loading={pending === "pause"}
            onclick={() => void perform("pause")}
          >
            {#snippet icon()}
              <Pause class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Pausar
          </Button>
        {:else if container.state === "paused"}
          <Button
            size="sm"
            variant="secondary"
            disabled={pending !== null}
            loading={pending === "unpause"}
            onclick={() => void perform("unpause")}
          >
            {#snippet icon()}
              <Play class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Reanudar
          </Button>
        {:else}
          <Button
            size="sm"
            variant="secondary"
            disabled={pending !== null}
            loading={pending === "start"}
            onclick={() => void perform("start")}
          >
            {#snippet icon()}
              <Play class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Iniciar
          </Button>
        {/if}

        <Button
          size="sm"
          variant="danger"
          disabled={pending !== null || deleting}
          onclick={() => (deleteOpen = true)}
        >
          {#snippet icon()}
            <Trash2 class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Eliminar
        </Button>

        <Menu label="Más acciones" align="end">
          <MenuItem onclick={() => void copyId()}>
            {#snippet icon()}
              <Copy class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Copiar ID
          </MenuItem>
          <MenuItem onclick={() => goToTab("inspect")}>
            {#snippet icon()}
              <ListTree class="icon icon--sm" aria-hidden="true" />
            {/snippet}
            Inspeccionar
          </MenuItem>
        </Menu>
      {/if}
    {/snippet}
  </PageHeader>

  {#if container === null}
    {#if resources.loading.containers || daemon.status === null}
      <div class="panel">
        <Skeleton rows={6} />
      </div>
    {:else if resources.errors.containers}
      <ErrorState
        title="No se pudieron cargar los contenedores"
        message={resources.errors.containers.message}
        details={resources.errors.containers.detail ?? undefined}
      >
        {#snippet action()}
          <Button variant="secondary" onclick={() => void resources.loadContainers()}>
            Reintentar
          </Button>
        {/snippet}
      </ErrorState>
    {:else}
      <ErrorState
        title="No se encontró el contenedor"
        message={`El contenedor ${id} no está en la lista actual.`}
      >
        {#snippet action()}
          <Button variant="secondary" onclick={() => router.navigate("#/containers")}>
            Volver a contenedores
          </Button>
        {/snippet}
      </ErrorState>
    {/if}
  {:else}
    <div class="detail__meta">
      <StatusBadge {status} />
      <span class="detail__id">
        <span class="mono">{shortId(container.id)}</span>
        <IconButton label="Copiar ID" title="Copiar ID" onclick={() => void copyId()}>
          <Copy class="icon icon--sm" aria-hidden="true" />
        </IconButton>
      </span>
      <span>Creado {formatDateTime(container.created * 1000)}</span>
      {#if container.composeProject}
        <span>
          Proyecto {container.composeProject}{container.composeService
            ? ` / ${container.composeService}`
            : ""}
        </span>
      {/if}
    </div>

    <Tabs
      label="Detalle del contenedor"
      {tabs}
      value={activeTab}
      onchange={(value) => goToTab(value)}
    >
      {#snippet panel(value)}
        {#if value === "resumen"}
          <SummaryTab containerId={container.id} {container} />
        {:else if value === "logs"}
          <LogsTab containerId={container.id} running={container.state === "running"} />
        {:else if value === "inspect"}
          <InspectTab containerId={container.id} />
        {:else if value === "terminal"}
          <TerminalTab containerId={container.id} running={container.state === "running"} />
        {:else if value === "stats"}
          <StatsTab containerId={container.id} running={container.state === "running"} />
        {/if}
      {/snippet}
    </Tabs>
  {/if}

  <Dialog bind:open={deleteOpen} title="Eliminar contenedor" description={deleteMessage} busy={deleting}>
    <div class="delete">
      <Checkbox
        label="Eliminar también los volúmenes anónimos"
        bind:checked={removeVolumes}
        disabled={deleting}
      />
      <p class="delete__warning">Esta acción no se puede deshacer.</p>
    </div>

    {#snippet actions()}
      <Button variant="secondary" disabled={deleting} onclick={() => (deleteOpen = false)}>
        Cancelar
      </Button>
      <Button variant="danger" loading={deleting} onclick={() => void removeContainer()}>
        Eliminar
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .detail__meta {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    margin: var(--space-4) 0;
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .detail__id {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-text);
  }

  .delete {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .delete__warning {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }
</style>

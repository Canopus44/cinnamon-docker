<script lang="ts">
  import { Play, RotateCw, Square } from "lucide-svelte";
  import { onDestroy, tick } from "svelte";
  import type { ContainerAction } from "../../api/client";
  import type { ContainerDto } from "../../api/types";
  import Badge from "../../components/Badge.svelte";
  import ContextMenu from "../../components/ContextMenu.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import Menu from "../../components/Menu.svelte";
  import MenuItem from "../../components/MenuItem.svelte";
  import StatusBadge from "../../components/StatusBadge.svelte";
  import { containerActions, pendingLabel, type ContainerPending } from "../../containers/actions";
  import {
    formatPorts,
    formatUptime,
    isActiveState,
    isContainerState,
    shortImage,
  } from "../../containers/format";
  import { router } from "../../router/router.svelte";
  import { stats } from "../../stores/stats.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import { formatBytes, formatPercent } from "../../utils/format";

  type Props = {
    container: ContainerDto;
    selected: boolean;
    onselect: () => void;
    ondelete: (container: ContainerDto) => void;
  };

  let { container, selected, onselect, ondelete }: Props = $props();

  let rowEl = $state<HTMLDivElement | null>(null);
  let contextOpen = $state(false);
  let contextX = $state(0);
  let contextY = $state(0);

  const active = $derived(isActiveState(container.state));
  const pending = $derived<ContainerPending | null>(containerActions.pendingFor(container.id));
  const badgeStatus = $derived(isContainerState(container.state) ? container.state : null);
  const secondary = $derived(
    [container.composeProject, container.composeService].filter(Boolean).join(" / "),
  );
  const healthLabels: Record<string, string> = {
    healthy: "Saludable",
    unhealthy: "No saludable",
    starting: "Iniciando",
  };
  const health = $derived(healthLabels[container.health] ?? null);
  const sample = $derived(stats.sample(container.id));
  const memoryPercent = $derived(
    sample ? Math.max(0, Math.min(sample.memoryPercent, 100)) : 0,
  );

  const canStart = $derived(!active && container.state !== "removing");
  const canStop = $derived(active);
  const canRestart = $derived(container.state === "running" || container.state === "paused");

  let statsId: string | null = null;

  $effect(() => {
    const id = container.id;
    if (!active) {
      if (statsId !== null) {
        void stats.stop(statsId);
        statsId = null;
      }
      return;
    }
    if (statsId === id) return;
    if (statsId !== null) void stats.stop(statsId);
    statsId = id;
    stats.start(id);
  });

  onDestroy(() => {
    if (statsId !== null) void stats.stop(statsId);
  });

  function isActionTarget(target: EventTarget | null): boolean {
    return (
      target instanceof Element &&
      target.closest("button, input, label, a, [role='menu'], [role='menuitem']") !== null
    );
  }

  function open(event: MouseEvent): void {
    if (isActionTarget(event.target)) return;
    router.navigate(`#/containers/${encodeURIComponent(container.id)}/logs`);
  }

  function inspect(): void {
    router.navigate(`#/containers/${encodeURIComponent(container.id)}/inspect`);
  }

  async function copyId(): Promise<void> {
    try {
      await navigator.clipboard.writeText(container.id);
      toasts.push({ kind: "success", title: "ID copiado" });
    } catch {
      toasts.push({ kind: "error", title: "No se pudo copiar el ID" });
    }
  }

  async function act(action: ContainerAction | "remove", fromContext: boolean): Promise<void> {
    contextOpen = false;
    if (fromContext) void tick().then(() => rowEl?.focus());
    if (action === "remove") {
      ondelete(container);
      return;
    }
    await containerActions.run(container.id, action);
  }

  async function inspectFrom(fromContext: boolean): Promise<void> {
    contextOpen = false;
    if (fromContext) await tick();
    rowEl?.focus();
    inspect();
  }

  async function copyFrom(fromContext: boolean): Promise<void> {
    contextOpen = false;
    if (fromContext) await tick();
    rowEl?.focus();
    await copyId();
  }

  function openContext(x: number, y: number): void {
    contextX = x;
    contextY = y;
    contextOpen = true;
  }

  function onContextMenu(event: MouseEvent): void {
    event.preventDefault();
    event.stopPropagation();
    openContext(event.clientX, event.clientY);
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.target !== event.currentTarget) return;

    if (event.key === "Enter") {
      event.preventDefault();
      router.navigate(`#/containers/${encodeURIComponent(container.id)}/logs`);
      return;
    }

    if (event.key === " ") {
      event.preventDefault();
      onselect();
      return;
    }

    if (event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey)) {
      event.preventDefault();
      const rect = rowEl?.getBoundingClientRect();
      if (rect) openContext(rect.left + 24, rect.top + rect.height);
    }
  }
</script>

{#snippet actionItems(fromContext: boolean)}
  {#if canStart}
    <MenuItem onclick={() => void act("start", fromContext)}>Iniciar</MenuItem>
  {/if}
  {#if canStop}
    <MenuItem onclick={() => void act("stop", fromContext)}>Detener</MenuItem>
  {/if}
  {#if canRestart}
    <MenuItem onclick={() => void act("restart", fromContext)}>Reiniciar</MenuItem>
  {/if}
  {#if container.state === "running"}
    <MenuItem onclick={() => void act("pause", fromContext)}>Pausar</MenuItem>
  {/if}
  {#if container.state === "paused"}
    <MenuItem onclick={() => void act("unpause", fromContext)}>Reanudar</MenuItem>
  {/if}
  <MenuItem separator />
  <MenuItem onclick={() => void inspectFrom(fromContext)}>Inspeccionar</MenuItem>
  <MenuItem onclick={() => void copyFrom(fromContext)}>Copiar ID</MenuItem>
  <MenuItem separator />
  <MenuItem destructive onclick={() => void act("remove", fromContext)}>Eliminar</MenuItem>
{/snippet}

<div
  class="row"
  class:row--selected={selected}
  role="row"
  aria-selected={selected ? "true" : "false"}
  tabindex="0"
  bind:this={rowEl}
  onclick={open}
  onkeydown={onKeydown}
  oncontextmenu={onContextMenu}
>
  <div class="row__cell row__cell--select" role="gridcell">
    <input
      type="checkbox"
      class="select"
      checked={selected}
      aria-label={`Seleccionar ${container.name}`}
      onchange={onselect}
    />
  </div>

  <div class="row__cell row__cell--name" role="gridcell">
    <div class="row__name">
      <span class="truncate" title={container.name}>{container.name}</span>
      {#if secondary}
        <span class="row__name-sub truncate" title={secondary}>{secondary}</span>
      {/if}
    </div>
  </div>

  <div class="row__cell col-image" role="gridcell" title={container.image}>
    <span class="truncate">{shortImage(container.image) || "-"}</span>
  </div>

  <div class="row__cell row__cell--state" role="gridcell">
    {#if badgeStatus}
      <StatusBadge status={badgeStatus} />
    {:else}
      <Badge>{container.state}</Badge>
    {/if}
    {#if health}
      <span class="row__health" data-health={container.health}>{health}</span>
    {/if}
  </div>

  <div class="row__cell col-ports" role="gridcell" title={formatPorts(container.ports)}>
    <span class="truncate mono">{formatPorts(container.ports)}</span>
  </div>

  <div class="row__cell row__cell--cpu num" role="gridcell">
    {sample ? formatPercent(sample.cpu) : "-"}
  </div>

  <div class="row__cell row__cell--ram" role="gridcell">
    {#if sample}
      <div class="row__ram">
        <span class="num truncate">{formatBytes(sample.memoryUsed)}</span>
        <div
          class="row__bar"
          role="progressbar"
          aria-label="Memoria usada"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(memoryPercent)}
        >
          <div class="row__bar-fill" style:width={`${memoryPercent}%`}></div>
        </div>
      </div>
    {:else}
      -
    {/if}
  </div>

  <div class="row__cell col-uptime" role="gridcell" title={container.status}>
    <span class="truncate">{formatUptime(container.status)}</span>
  </div>

  <div class="row__cell row__cell--actions" role="gridcell">
    {#if pending}
      <span class="row__pending">{pendingLabel(pending)}</span>
    {:else}
      <div class="row__actions">
        {#if canStart}
          <IconButton label="Iniciar" title="Iniciar" onclick={() => void act("start", false)}>
            <Play class="icon icon--sm" aria-hidden="true" />
          </IconButton>
        {/if}
        {#if canStop}
          <IconButton label="Detener" title="Detener" onclick={() => void act("stop", false)}>
            <Square class="icon icon--sm" aria-hidden="true" />
          </IconButton>
        {/if}
        {#if canRestart}
          <IconButton label="Reiniciar" title="Reiniciar" onclick={() => void act("restart", false)}>
            <RotateCw class="icon icon--sm" aria-hidden="true" />
          </IconButton>
        {/if}
        <Menu label="Más acciones">
          {@render actionItems(false)}
        </Menu>
      </div>
    {/if}
  </div>

  <div class="row__menu-host">
    <ContextMenu
      bind:open={contextOpen}
      x={contextX}
      y={contextY}
      label={`Acciones de ${container.name}`}
    >
      {@render actionItems(true)}
    </ContextMenu>
  </div>
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: var(--container-grid);
    column-gap: var(--space-2);
    align-items: center;
    height: var(--container-row-height);
    padding: 0 var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    cursor: pointer;
    outline: none;
  }

  .row:hover {
    background: var(--color-surface-2);
  }

  .row--selected,
  .row--selected:hover {
    background: var(--color-selected-bg);
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--focus-ring-color);
    outline-offset: calc(var(--focus-ring-offset) * -1);
  }

  .row__cell {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .row__cell--select {
    justify-content: center;
  }

  .select {
    width: var(--icon-size-md);
    height: var(--icon-size-md);
    margin: 0;
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .row__name {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .row__name .truncate:first-child {
    color: var(--color-text);
    font-weight: var(--weight-medium);
  }

  .row__name-sub {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .row__cell--state {
    gap: var(--space-1);
    overflow: visible;
  }

  .row__health {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .row__health[data-health="unhealthy"] {
    color: var(--color-danger-ink);
  }

  .row__health[data-health="healthy"] {
    color: var(--color-running-ink);
  }

  .row__cell--ram {
    overflow: hidden;
  }

  .row__ram {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    width: 100%;
    min-width: 0;
  }

  .row__bar {
    height: var(--space-1);
    overflow: hidden;
    border-radius: var(--radius-full);
    background: var(--progress-track);
  }

  .row__bar-fill {
    height: 100%;
    border-radius: var(--radius-full);
    background: var(--progress-fill);
    transition: width var(--duration-base) var(--ease-standard);
  }

  .row__cell--actions {
    justify-content: flex-end;
    overflow: visible;
  }

  .row__actions {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    visibility: hidden;
  }

  .row:hover .row__actions,
  .row:focus .row__actions,
  .row:focus-within .row__actions {
    visibility: visible;
  }

  .row__pending {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  .row__menu-host {
    display: contents;
  }

  @media (max-width: 1099px) {
    .col-ports,
    .col-uptime {
      display: none;
    }
  }

  @media (max-width: 899px) {
    .col-image {
      display: none;
    }
  }
</style>

<script lang="ts">
  import { ChevronDown, ChevronRight } from "lucide-svelte";
  import { SvelteSet } from "svelte/reactivity";
  import type { ContainerDto } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import { containerActions } from "../../containers/actions";
  import { isActiveState } from "../../containers/format";
  import ContainerRow from "./ContainerRow.svelte";

  type Props = {
    containers: ContainerDto[];
    grouped: boolean;
    selected: SvelteSet<string>;
    ondelete: (container: ContainerDto) => void;
  };

  let { containers, grouped, selected, ondelete }: Props = $props();

  type Group = {
    project: string;
    label: string;
    containers: ContainerDto[];
  };

  type FlatItem =
    | ({ kind: "group" } & Group)
    | { kind: "row"; container: ContainerDto };

  const collapsed = new SvelteSet<string>();
  const overscan = 6;

  let scroller = $state<HTMLDivElement | null>(null);
  let probe = $state<HTMLDivElement | null>(null);
  let selectAllEl = $state<HTMLInputElement | null>(null);
  let scrollTop = $state(0);
  let viewport = $state(0);
  let rowHeight = $state(0);

  function groupContainers(items: ContainerDto[]): Group[] {
    const buckets = new Map<string, ContainerDto[]>();
    for (const container of items) {
      const project = container.composeProject ?? "";
      const bucket = buckets.get(project);
      if (bucket) bucket.push(container);
      else buckets.set(project, [container]);
    }

    const groups: Group[] = [];
    for (const [project, list] of buckets) {
      groups.push({ project, label: project || "Sin proyecto", containers: list });
    }

    groups.sort((a, b) => {
      if (a.project === "") return 1;
      if (b.project === "") return -1;
      return a.label.localeCompare(b.label, "es", { sensitivity: "base" });
    });

    return groups;
  }

  const groups = $derived(grouped ? groupContainers(containers) : []);

  const flat = $derived.by<FlatItem[]>(() => {
    if (!grouped) return containers.map((container) => ({ kind: "row", container }));

    const items: FlatItem[] = [];
    for (const group of groups) {
      items.push({ kind: "group", ...group });
      if (collapsed.has(group.project)) continue;
      for (const container of group.containers) {
        items.push({ kind: "row", container });
      }
    }
    return items;
  });

  const start = $derived(
    rowHeight > 0 ? Math.max(0, Math.floor(scrollTop / rowHeight) - overscan) : 0,
  );
  const end = $derived(
    rowHeight > 0
      ? Math.min(flat.length, start + Math.ceil(viewport / rowHeight) + overscan * 2)
      : 0,
  );
  const visible = $derived(flat.slice(start, end));
  const topOffset = $derived(start * rowHeight);
  const bottomOffset = $derived(Math.max(0, (flat.length - end) * rowHeight));

  const selectedCount = $derived(containers.filter((container) => selected.has(container.id)).length);
  const allSelected = $derived(containers.length > 0 && selectedCount === containers.length);

  $effect(() => {
    const element = scroller;
    const measure = probe;
    if (!element || !measure) return;

    const update = () => {
      viewport = element.clientHeight;
      rowHeight = measure.offsetHeight;
    };

    update();
    const observer = new ResizeObserver(update);
    observer.observe(element);
    observer.observe(measure);
    return () => observer.disconnect();
  });

  $effect(() => {
    if (!selectAllEl) return;
    selectAllEl.indeterminate = selectedCount > 0 && !allSelected;
  });

  function onScroll(event: Event): void {
    scrollTop = (event.currentTarget as HTMLDivElement).scrollTop;
  }

  function toggle(id: string): void {
    if (selected.has(id)) selected.delete(id);
    else selected.add(id);
  }

  function toggleAll(): void {
    if (allSelected) {
      for (const container of containers) selected.delete(container.id);
      return;
    }
    for (const container of containers) selected.add(container.id);
  }

  function toggleGroup(project: string): void {
    if (collapsed.has(project)) collapsed.delete(project);
    else collapsed.add(project);
  }

  function groupAction(group: Group, action: "start" | "stop"): void {
    const ids = group.containers
      .filter((container) =>
        action === "start" ? !isActiveState(container.state) : isActiveState(container.state),
      )
      .map((container) => container.id);
    if (ids.length > 0) void containerActions.runMany(ids, action);
  }
</script>

<div
  class="table"
  role="grid"
  aria-label="Contenedores"
  aria-rowcount={flat.length + 1}
  bind:this={scroller}
  onscroll={onScroll}
>
  <div class="head" role="row">
    <div class="head__cell head__cell--select" role="columnheader">
      <input
        type="checkbox"
        class="select"
        bind:this={selectAllEl}
        checked={allSelected}
        aria-label="Seleccionar los contenedores filtrados"
        onchange={toggleAll}
      />
    </div>
    <div class="head__cell" role="columnheader">Nombre</div>
    <div class="head__cell col-image" role="columnheader">Imagen</div>
    <div class="head__cell" role="columnheader">Estado</div>
    <div class="head__cell col-ports" role="columnheader">Puertos</div>
    <div class="head__cell" role="columnheader">CPU</div>
    <div class="head__cell" role="columnheader">RAM</div>
    <div class="head__cell col-uptime" role="columnheader">Tiempo</div>
    <div class="head__cell head__cell--actions" role="columnheader">
      <span class="sr-only">Acciones</span>
    </div>
  </div>

  <div class="spacer" style:height={`${topOffset}px`}></div>

  {#each visible as item (item.kind === "group" ? `group:${item.project}` : `row:${item.container.id}`)}
    {#if item.kind === "group"}
      <div class="group" role="row">
        <div class="group__inner" role="gridcell">
          <button
            type="button"
            class="group__toggle"
            aria-expanded={!collapsed.has(item.project)}
            onclick={() => toggleGroup(item.project)}
          >
            {#if collapsed.has(item.project)}
              <ChevronRight class="icon icon--sm" aria-hidden="true" />
            {:else}
              <ChevronDown class="icon icon--sm" aria-hidden="true" />
            {/if}
            <span class="group__name truncate">{item.label}</span>
            <span class="group__count num">{item.containers.length}</span>
          </button>

          <div class="group__actions">
            {#if item.containers.some((container) => !isActiveState(container.state))}
              <Button size="sm" variant="ghost" onclick={() => groupAction(item, "start")}>
                Iniciar
              </Button>
            {/if}
            {#if item.containers.some((container) => isActiveState(container.state))}
              <Button size="sm" variant="ghost" onclick={() => groupAction(item, "stop")}>
                Detener
              </Button>
            {/if}
          </div>
        </div>
      </div>
    {:else}
      <ContainerRow
        container={item.container}
        selected={selected.has(item.container.id)}
        onselect={() => toggle(item.container.id)}
        {ondelete}
      />
    {/if}
  {/each}

  <div class="spacer" style:height={`${bottomOffset}px`}></div>
  <div class="probe" bind:this={probe} aria-hidden="true"></div>
</div>

<style>
  .table {
    --container-row-height: calc(var(--layout-row-height) + var(--space-2));
    --container-grid: auto minmax(0, 2.2fr) minmax(0, 1.4fr) auto minmax(0, 1.2fr) minmax(0, 0.6fr)
      minmax(0, 1.1fr) minmax(0, 0.9fr) auto;

    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .head {
    position: sticky;
    top: 0;
    z-index: var(--z-sticky);
    display: grid;
    grid-template-columns: var(--container-grid);
    column-gap: var(--space-2);
    align-items: center;
    flex: none;
    height: var(--container-row-height);
    padding: 0 var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    background: var(--color-surface-1);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    letter-spacing: var(--tracking-wide);
    text-transform: uppercase;
  }

  .head__cell {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .head__cell--select,
  .head__cell--actions {
    display: flex;
    justify-content: center;
  }

  .head__cell--actions {
    justify-content: flex-end;
  }

  .select {
    width: var(--icon-size-md);
    height: var(--icon-size-md);
    margin: 0;
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .spacer {
    flex: none;
  }

  .probe {
    position: absolute;
    top: 0;
    left: 0;
    width: 0;
    height: var(--container-row-height);
    visibility: hidden;
    pointer-events: none;
  }

  .group {
    flex: none;
    height: var(--container-row-height);
    border-bottom: var(--border-width) solid var(--color-border);
    background: var(--color-surface-2);
  }

  .group__inner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    height: 100%;
    padding: 0 var(--space-3);
  }

  .group__toggle {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    color: var(--color-text);
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
  }

  .group__toggle:hover {
    color: var(--color-accent);
  }

  .group__name {
    min-width: 0;
  }

  .group__count {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .group__actions {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    flex: none;
  }

  @media (max-width: 1099px) {
    .table {
      --container-grid: auto minmax(0, 2.4fr) minmax(0, 1.6fr) auto minmax(0, 0.7fr)
        minmax(0, 1.2fr) auto;
    }

    .col-ports,
    .col-uptime {
      display: none;
    }
  }

  @media (max-width: 899px) {
    .table {
      --container-grid: auto minmax(0, 2.6fr) auto minmax(0, 0.8fr) minmax(0, 1.4fr) auto;
    }

    .col-image {
      display: none;
    }
  }
</style>

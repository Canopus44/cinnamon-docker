<script lang="ts">
  import { ChevronRight, CircleHelp, RefreshCw } from "lucide-svelte";
  import { tick } from "svelte";
  import { router, type RouteSection } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { isResourceSection, resources } from "../stores/resources.svelte";
  import { search } from "../stores/search.svelte";
  import DaemonPopover from "./DaemonPopover.svelte";
  import IconButton from "./IconButton.svelte";
  import SearchField from "./SearchField.svelte";

  type Props = {
    onopenshortcuts: () => void;
  };

  let { onopenshortcuts }: Props = $props();

  const labels: Record<RouteSection, string> = {
    containers: "Contenedores",
    images: "Imágenes",
    volumes: "Volúmenes",
    settings: "Ajustes",
    about: "Acerca de",
  };

  const placeholders: Record<"containers" | "images" | "volumes", string> = {
    containers: "Buscar contenedores",
    images: "Buscar imágenes",
    volumes: "Buscar volúmenes",
  };

  const section = $derived(router.route.section);
  const label = $derived(labels[section]);
  const searchSection = $derived(isResourceSection(section) ? section : null);
  const canSearch = $derived(searchSection !== null);
  const detail = $derived(router.route.id);

  function refresh(): void {
    if (isResourceSection(section)) {
      if (daemon.isRunning) {
        void resources.refresh(section);
      } else {
        void daemon.retry();
      }
      return;
    }
    void daemon.refresh(true);
  }

  $effect(() => {
    const request = search.focusRequest;
    if (request === 0 || !canSearch) return;
    void tick().then(() => document.getElementById(`search-${section}`)?.focus());
  });
</script>

<header class="topbar">
  <div class="topbar__heading">
    {#if detail}
      <nav class="topbar__breadcrumb" aria-label="Ruta de navegación">
        <a href={`#/${section}`}>{label}</a>
        <ChevronRight class="icon icon--xs" aria-hidden="true" />
        <span class="truncate">{detail.length > 18 ? `${detail.slice(0, 18)}...` : detail}</span>
      </nav>
    {:else}
      <p class="topbar__section">{label}</p>
    {/if}
  </div>

  {#if searchSection}
    <div class="topbar__search">
      <SearchField
        id={`search-${searchSection}`}
        value={search.getQuery(searchSection)}
        placeholder={placeholders[searchSection]}
        disabled={!daemon.isRunning}
        oninput={(value) => search.setQuery(searchSection, value)}
      />
    </div>
  {/if}

  <div class="topbar__actions">
    <DaemonPopover />

    <IconButton
      label="Actualizar datos"
      title="Actualizar datos"
      disabled={daemon.loading}
      onclick={refresh}
    >
      <RefreshCw class="icon icon--sm" aria-hidden="true" />
    </IconButton>

    <IconButton
      label="Ver atajos de teclado"
      title="Atajos de teclado (?)"
      onclick={onopenshortcuts}
    >
      <CircleHelp class="icon icon--sm" aria-hidden="true" />
    </IconButton>
  </div>
</header>

<style>
  .topbar {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: var(--z-sticky);
    display: flex;
    align-items: center;
    gap: var(--space-4);
    height: var(--layout-topbar-height);
    padding: 0 var(--layout-content-padding);
    background: var(--material-topbar-bg);
    backdrop-filter: blur(var(--material-blur)) saturate(var(--material-saturate));
    -webkit-backdrop-filter: blur(var(--material-blur)) saturate(var(--material-saturate));
    box-shadow: inset 0 1px 0 var(--color-border-strong);
  }

  .topbar__heading {
    display: flex;
    align-items: center;
    min-width: 0;
  }

  .topbar__section {
    min-width: 0;
    overflow: hidden;
    color: var(--color-text);
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .topbar__breadcrumb {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .topbar__breadcrumb a {
    color: var(--color-text-muted);
  }

  .topbar__breadcrumb a:hover {
    color: var(--color-text);
  }

  .topbar__search {
    flex: 1 1 12rem;
    min-width: 0;
    max-width: 22rem;
  }

  .topbar__actions {
    display: flex;
    align-items: center;
    gap: var(--control-gap-tight);
    margin-left: auto;
  }

  @media (max-width: 999px) {
    .topbar__section {
      display: none;
    }
  }

  @media (max-width: 760px) {
    .topbar__breadcrumb {
      display: none;
    }

    .topbar__search {
      flex-basis: 8rem;
    }
  }
</style>

<script lang="ts">
  import { CircleHelp, RefreshCw } from "lucide-svelte";
  import { tick } from "svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { isResourceSection, resources, type ResourceSection } from "../stores/resources.svelte";
  import { search } from "../stores/search.svelte";
  import DaemonPopover from "./DaemonPopover.svelte";
  import IconButton from "./IconButton.svelte";
  import SearchField from "./SearchField.svelte";

  type Props = {
    onopenshortcuts: () => void;
  };

  let { onopenshortcuts }: Props = $props();

  const placeholders: Record<ResourceSection, string> = {
    containers: "Buscar contenedores",
    images: "Buscar imágenes",
    volumes: "Buscar volúmenes",
    networks: "Buscar redes",
  };

  const section = $derived(router.route.section);
  const searchSection = $derived(isResourceSection(section) ? section : null);
  const canSearch = $derived(searchSection !== null);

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

  @media (max-width: 760px) {
    .topbar__search {
      flex-basis: 8rem;
    }
  }
</style>

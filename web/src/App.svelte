<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  type AppInfo = {
    name: string;
    version: string;
    tauriVersion: string;
  };

  const sections = [
    { id: "containers", label: "Contenedores" },
    { id: "images", label: "Imágenes" },
    { id: "volumes", label: "Volúmenes" },
    { id: "settings", label: "Ajustes" },
  ] as const;

  type SectionId = (typeof sections)[number]["id"];

  let active = $state<SectionId>("containers");
  let info = $state<AppInfo | null>(null);
  let loadError = $state<string | null>(null);

  const activeLabel = $derived(sections.find((section) => section.id === active)?.label ?? "");

  onMount(async () => {
    try {
      info = await invoke<AppInfo>("app_info");
    } catch (error) {
      loadError = error instanceof Error ? error.message : String(error);
    }
  });
</script>

<div class="shell">
  <aside class="sidebar">
    <div class="brand">
      <span class="brand__name truncate">Docker Cinnamon</span>
    </div>

    <nav class="nav" aria-label="Secciones">
      {#each sections as section}
        <button
          type="button"
          class="nav__item"
          class:nav__item--active={section.id === active}
          aria-current={section.id === active ? "page" : undefined}
          onclick={() => (active = section.id)}
        >
          {section.label}
        </button>
      {/each}
    </nav>
  </aside>

  <header class="topbar">
    <h1 class="topbar__title truncate">{activeLabel}</h1>

    {#if info}
      <p class="topbar__meta mono truncate">
        {info.name} {info.version} · Tauri {info.tauriVersion}
      </p>
    {:else if loadError}
      <p class="topbar__error" role="alert">
        No se pudo leer la información de la app: {loadError}
      </p>
    {/if}
  </header>

  <main class="content" aria-label={activeLabel}></main>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: var(--layout-sidebar-width) minmax(0, 1fr);
    grid-template-rows: var(--layout-topbar-height) minmax(0, 1fr);
    grid-template-areas:
      "sidebar topbar"
      "sidebar content";
    height: 100%;
    background: var(--color-bg);
  }

  .sidebar {
    grid-area: sidebar;
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    padding: var(--space-4) var(--space-3);
    background: var(--color-surface-1);
    border-right: var(--border-width) solid var(--color-border);
  }

  .brand {
    display: flex;
    align-items: center;
    min-height: var(--layout-row-height);
    padding: 0 var(--space-2);
  }

  .brand__name {
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .nav__item {
    display: flex;
    align-items: center;
    min-height: var(--layout-row-height);
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    text-align: left;
    transition:
      background var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard);
  }

  .nav__item:hover {
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .nav__item--active {
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .topbar {
    grid-area: topbar;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding: 0 var(--space-6);
    background: var(--color-surface-1);
    border-bottom: var(--border-width) solid var(--color-border);
  }

  .topbar__title {
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
  }

  .topbar__meta {
    color: var(--color-text-subtle);
  }

  .topbar__error {
    color: var(--color-danger);
    font-size: var(--text-sm);
  }

  .content {
    grid-area: content;
    padding: var(--space-6);
    overflow: auto;
  }
</style>

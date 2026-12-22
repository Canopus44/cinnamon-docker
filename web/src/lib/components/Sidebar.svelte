<script lang="ts">
  import { Boxes, HardDrive, Info, Layers, Network, Settings } from "lucide-svelte";
  import { router } from "../router/router.svelte";
  import Tooltip from "./Tooltip.svelte";

  const primary = [
    { section: "containers", label: "Contenedores", href: "#/containers", icon: Boxes },
    { section: "images", label: "Imágenes", href: "#/images", icon: Layers },
    { section: "volumes", label: "Volúmenes", href: "#/volumes", icon: HardDrive },
    { section: "networks", label: "Redes", href: "#/networks", icon: Network },
  ] as const;

  const secondary = [
    { section: "settings", label: "Ajustes", href: "#/settings", icon: Settings },
    { section: "about", label: "Acerca de", href: "#/about", icon: Info },
  ] as const;
</script>

<aside class="sidebar" aria-label="Navegación principal">
  <a class="brand" href="#/containers" aria-label="Docker Cinnamon, ir a contenedores">
    <img class="brand__icon" src="/icon.svg" alt="" width="22" height="22" />
    <span class="brand__name">Docker Cinnamon</span>
  </a>

  <nav class="nav" aria-label="Recursos de Docker">
    {#each primary as item (item.section)}
      <Tooltip content={item.label} placement="right">
        <a
          class="nav__item"
          class:nav__item--active={router.route.section === item.section}
          aria-current={router.route.section === item.section ? "page" : undefined}
          href={item.href}
        >
          <item.icon class="icon" aria-hidden="true" />
          <span class="nav__label">{item.label}</span>
        </a>
      </Tooltip>
    {/each}
  </nav>

  <nav class="nav nav--bottom" aria-label="Aplicación">
    {#each secondary as item (item.section)}
      <Tooltip content={item.label} placement="right">
        <a
          class="nav__item"
          class:nav__item--active={router.route.section === item.section}
          aria-current={router.route.section === item.section ? "page" : undefined}
          href={item.href}
        >
          <item.icon class="icon" aria-hidden="true" />
          <span class="nav__label">{item.label}</span>
        </a>
      </Tooltip>
    {/each}
  </nav>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    height: 100%;
    min-height: 0;
    padding: var(--space-4) var(--space-3);
    background: var(--material-sidebar-bg);
    backdrop-filter: blur(var(--material-blur)) saturate(var(--material-saturate));
    -webkit-backdrop-filter: blur(var(--material-blur)) saturate(var(--material-saturate));
    box-shadow: inset 0 1px 0 var(--color-border-strong);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    min-height: var(--layout-row-height);
    padding: 0 var(--space-2);
    color: var(--color-text);
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
  }

  .brand:hover {
    text-decoration: none;
    color: var(--color-text);
  }

  .brand__icon {
    flex: none;
    width: var(--space-6);
    height: var(--space-6);
  }

  .brand__name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .nav--bottom {
    margin-top: auto;
  }

  .nav__item {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    width: 100%;
    min-height: var(--layout-row-height);
    padding: 0 var(--space-3);
    border-radius: var(--radius-sm);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    text-align: left;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard);
  }

  .nav__item:hover {
    background: var(--color-surface-2);
    color: var(--color-text);
    text-decoration: none;
  }

  .nav__item--active {
    background: var(--color-selected-bg);
    color: var(--color-text);
  }

  .nav__label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 899px) {
    .sidebar {
      padding: var(--space-4) var(--space-2);
      align-items: center;
    }

    .brand {
      justify-content: center;
      padding: 0;
    }

    .brand__name,
    .nav__label {
      display: none;
    }

    .nav {
      width: 100%;
      align-items: center;
    }

    .nav__item {
      justify-content: center;
      padding: 0;
    }
  }
</style>

<script lang="ts">
  import type { Snippet } from "svelte";
  import Sidebar from "./Sidebar.svelte";
  import Topbar from "./Topbar.svelte";

  type Props = {
    onopenshortcuts: () => void;
    children: Snippet;
  };

  let { onopenshortcuts, children }: Props = $props();
</script>

<a class="skip-link" href="#main-content">Saltar al contenido</a>

<div class="shell">
  <Sidebar />

  <div class="workspace">
    <Topbar {onopenshortcuts} />
    <main id="main-content" class="main" tabindex="-1">
      <div class="main__inner">{@render children()}</div>
    </main>
  </div>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: var(--layout-sidebar-width) minmax(0, 1fr);
    height: 100%;
    background: var(--color-bg);
  }

  .workspace {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    height: 100%;
    overflow: hidden;
  }

  .main {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: calc(var(--layout-topbar-height) + var(--space-6)) var(--layout-content-padding)
      var(--space-6);
    scroll-padding-top: calc(var(--layout-topbar-height) + var(--space-4));
  }

  .main:focus-visible {
    outline: none;
  }

  .main__inner {
    width: 100%;
    max-width: var(--layout-content-max);
    margin: 0 auto;
  }

  .skip-link {
    position: fixed;
    top: var(--space-3);
    left: var(--space-3);
    z-index: var(--z-tooltip);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--color-accent);
    color: var(--color-on-accent);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    transform: translateY(calc(-100% - var(--space-6)));
  }

  .skip-link:focus {
    transform: translateY(0);
    text-decoration: none;
  }

  @media (max-width: 899px) {
    .shell {
      grid-template-columns: calc(var(--space-10) + var(--space-2)) minmax(0, 1fr);
    }

    .main {
      padding-right: var(--space-4);
      padding-left: var(--space-4);
    }
  }
</style>

<script lang="ts">
  import { Ellipsis } from "lucide-svelte";
  import { tick } from "svelte";
  import type { Snippet } from "svelte";
  import { positionPopover } from "../motion/popover";
  import { animateOpen } from "../motion/spring";
  import IconButton from "./IconButton.svelte";

  type Props = {
    label: string;
    align?: "start" | "end";
    children: Snippet;
    onopenchange?: (open: boolean) => void;
  };

  let { label, align = "start", children, onopenchange }: Props = $props();

  let anchorEl = $state<HTMLSpanElement | null>(null);
  let panelEl = $state<HTMLDivElement | null>(null);
  let open = $state(false);

  function getItems(): HTMLElement[] {
    if (!panelEl) return [];
    return Array.from(panelEl.querySelectorAll<HTMLElement>('[role="menuitem"]:not(:disabled)'));
  }

  async function openMenu() {
    open = true;
    onopenchange?.(true);
    await tick();
    getItems()[0]?.focus();
  }

  function close(returnFocus: boolean) {
    if (!open) return;
    open = false;
    onopenchange?.(false);
    if (returnFocus) {
      anchorEl?.querySelector<HTMLButtonElement>("button")?.focus();
    }
  }

  function toggle() {
    if (open) {
      close(true);
    } else {
      void openMenu();
    }
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Tab") {
      close(false);
      return;
    }

    const items = getItems();
    if (items.length === 0) return;

    const active = document.activeElement;
    const current = active instanceof HTMLElement ? items.indexOf(active) : -1;

    switch (event.key) {
      case "ArrowDown":
        event.preventDefault();
        items[(current + 1) % items.length]?.focus();
        break;
      case "ArrowUp":
        event.preventDefault();
        items[(current - 1 + items.length) % items.length]?.focus();
        break;
      case "Home":
        event.preventDefault();
        items[0]?.focus();
        break;
      case "End":
        event.preventDefault();
        items[items.length - 1]?.focus();
        break;
    }
  }

  function onPanelClick(event: MouseEvent) {
    const target = event.target;
    if (target instanceof Element && target.closest('[role="menuitem"]')) {
      close(false);
    }
  }

  function enter(node: HTMLElement) {
    const controls = animateOpen(node, {
      from: { opacity: 0, transform: "scale(0.98)" },
      to: { opacity: 1, transform: "scale(1)" },
    });
    return {
      destroy() {
        controls.cancel();
      },
    };
  }

  $effect(() => {
    if (!open || !anchorEl || !panelEl) return;
    return positionPopover(anchorEl, panelEl, {
      placement: align === "end" ? "bottom-end" : "bottom-start",
    });
  });

  $effect(() => {
    if (!open) return;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node)) return;
      if (panelEl?.contains(target) || anchorEl?.contains(target)) return;
      close(false);
    };
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        close(true);
      }
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKey);
    };
  });
</script>

<div class="menu">
  <span class="menu__anchor" bind:this={anchorEl}>
    <IconButton label={label} title={label} onclick={toggle}>
      <Ellipsis class="icon icon--md" aria-hidden="true" />
    </IconButton>
  </span>

  {#if open}
    <div
      class="menu__panel"
      bind:this={panelEl}
      role="menu"
      aria-label={label}
      tabindex="-1"
      use:enter
      onkeydown={onKeydown}
      onclick={onPanelClick}
    >
      {@render children()}
    </div>
  {/if}
</div>

<style>
  .menu {
    position: relative;
    display: inline-flex;
  }

  .menu__anchor {
    display: inline-flex;
  }

  .menu__panel {
    position: fixed;
    top: var(--popover-offscreen);
    left: var(--popover-offscreen);
    z-index: var(--z-overlay);
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: var(--menu-min-width);
    padding: var(--menu-padding);
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
    box-shadow: var(--shadow-2);
  }
</style>

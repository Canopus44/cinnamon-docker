<script lang="ts">
  import { computePosition, flip, shift, size, type Placement, type VirtualElement } from "@floating-ui/dom";
  import { tick } from "svelte";
  import type { Snippet } from "svelte";
  import { animateOpen } from "../motion/spring";

  type Props = {
    x: number;
    y: number;
    label?: string;
    open?: boolean;
    onclose?: () => void;
    children: Snippet;
  };

  let { x, y, label = "Menú contextual", open = $bindable(false), onclose, children }: Props =
    $props();

  let panelEl = $state<HTMLDivElement | null>(null);

  function close(restoreFocus = true): void {
    if (!open) return;
    open = false;
    if (restoreFocus) previousFocus?.focus();
    onclose?.();
  }

  let previousFocus: HTMLElement | null = null;

  function getItems(): HTMLElement[] {
    if (!panelEl) return [];
    return Array.from(panelEl.querySelectorAll<HTMLElement>('[role="menuitem"]:not(:disabled)'));
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.preventDefault();
      close();
      return;
    }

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

  function onPanelClick(event: MouseEvent): void {
    const target = event.target;
    if (target instanceof Element && target.closest('[role="menuitem"]:not(:disabled)')) {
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

  function originFor(placement: Placement): string {
    const [side] = placement.split("-");
    if (side === "top") return "bottom left";
    if (side === "left") return "right top";
    if (side === "right") return "left top";
    return "top left";
  }

  $effect(() => {
    if (!open || !panelEl) return;

    previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;

    const rect = new DOMRect(x, y, 0, 0);
    const reference: VirtualElement = { getBoundingClientRect: () => rect };
    let cancelled = false;

    void computePosition(reference, panelEl, {
      strategy: "fixed",
      placement: "bottom-start",
      middleware: [flip({ padding: 8 }), shift({ padding: 8 }), size({ padding: 8 })],
    }).then((result) => {
      if (cancelled || !panelEl) return;
      panelEl.style.left = `${result.x}px`;
      panelEl.style.top = `${result.y}px`;
      panelEl.style.transformOrigin = originFor(result.placement);
    });

    void tick().then(() => {
      if (!cancelled) getItems()[0]?.focus();
    });

    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (target instanceof Node && panelEl?.contains(target)) return;
      close();
    };
    const onViewportChange = () => close(false);

    document.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("resize", onViewportChange);
    window.addEventListener("scroll", onViewportChange, true);

    return () => {
      cancelled = true;
      document.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("resize", onViewportChange);
      window.removeEventListener("scroll", onViewportChange, true);
    };
  });
</script>

{#if open}
  <div
    class="context-menu"
    bind:this={panelEl}
    role="menu"
    aria-label={label}
    tabindex="-1"
    data-popover-open
    use:enter
    onkeydown={onKeydown}
    onclick={onPanelClick}
  >
    {@render children()}
  </div>
{/if}

<style>
  .context-menu {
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

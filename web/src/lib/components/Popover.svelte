<script lang="ts">
  import type { Placement } from "@floating-ui/dom";
  import { tick } from "svelte";
  import type { Snippet } from "svelte";
  import { positionPopover } from "../motion/popover";
  import { animateOpen } from "../motion/spring";

  type Props = {
    label: string;
    open?: boolean;
    placement?: Placement;
    onclose?: () => void;
    trigger: Snippet;
    children: Snippet;
  };

  let {
    label,
    open = $bindable(false),
    placement = "bottom-end",
    onclose,
    trigger,
    children,
  }: Props = $props();

  let anchorEl = $state<HTMLSpanElement | null>(null);
  let panelEl = $state<HTMLDivElement | null>(null);

  function close(returnFocus = true): void {
    if (!open) return;
    open = false;
    if (returnFocus) {
      anchorEl?.querySelector<HTMLElement>("button, [href]")?.focus();
    }
    onclose?.();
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
    return positionPopover(anchorEl, panelEl, { placement });
  });

  $effect(() => {
    if (!open || !panelEl) return;
    void tick().then(() => panelEl?.focus());

    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node)) return;
      if (panelEl?.contains(target) || anchorEl?.contains(target)) return;
      close(false);
    };
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        close();
      }
    };
    const onViewportChange = () => close(false);

    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKey);
    window.addEventListener("resize", onViewportChange);
    window.addEventListener("scroll", onViewportChange, true);

    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKey);
      window.removeEventListener("resize", onViewportChange);
      window.removeEventListener("scroll", onViewportChange, true);
    };
  });
</script>

<span class="popover__anchor" bind:this={anchorEl}>
  {@render trigger()}
</span>

{#if open}
  <div
    class="popover__panel"
    bind:this={panelEl}
    role="dialog"
    aria-label={label}
    tabindex="-1"
    data-popover-open
    use:enter
  >
    {@render children()}
  </div>
{/if}

<style>
  .popover__anchor {
    display: inline-flex;
    min-width: 0;
  }

  .popover__panel {
    position: fixed;
    top: var(--popover-offscreen);
    left: var(--popover-offscreen);
    z-index: var(--z-overlay);
    width: max-content;
    min-width: var(--layout-panel-width);
    max-width: min(26rem, calc(100vw - var(--space-8)));
    max-height: calc(100dvh - var(--space-8));
    padding: var(--space-4);
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
    box-shadow: var(--shadow-2);
  }

  .popover__panel:focus-visible {
    outline: none;
  }
</style>

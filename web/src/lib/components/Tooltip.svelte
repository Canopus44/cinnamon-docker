<script lang="ts">
  import type { Placement } from "@floating-ui/dom";
  import type { Snippet } from "svelte";
  import { positionPopover } from "../motion/popover";
  import { animateOpen } from "../motion/spring";

  type Props = {
    content: string;
    placement?: Placement;
    delay?: number;
    children: Snippet;
  };

  let { content, placement = "top", delay = 500, children }: Props = $props();

  const uid = $props.id();
  const tooltipId = `tooltip-${uid}`;

  let triggerEl = $state<HTMLSpanElement | null>(null);
  let bubbleEl = $state<HTMLSpanElement | null>(null);
  let open = $state(false);
  let timer: ReturnType<typeof setTimeout> | null = null;

  function clearTimer() {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  }

  function scheduleOpen() {
    if (open || !content) return;
    clearTimer();
    timer = setTimeout(() => {
      open = true;
    }, delay);
  }

  function hide() {
    clearTimer();
    open = false;
  }

  function onFocusOut(event: FocusEvent) {
    const next = event.relatedTarget;
    if (next instanceof Node && triggerEl?.contains(next)) return;
    hide();
  }

  // aria-describedby debe vivir en el control enfocable, no en el wrapper.
  function describedControl(): HTMLElement | null {
    return (
      triggerEl?.querySelector<HTMLElement>(
        'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])',
      ) ?? null
    );
  }

  function enter(node: HTMLElement) {
    const controls = animateOpen(node);
    return {
      destroy() {
        controls.cancel();
      },
    };
  }

  $effect(() => {
    if (!open || !triggerEl || !bubbleEl) return;
    return positionPopover(triggerEl, bubbleEl, { placement });
  });

  $effect(() => {
    if (!open) return;
    const control = describedControl();
    if (!control) return;

    const previous = control.getAttribute("aria-describedby");
    const ids = new Set((previous ?? "").split(/\s+/).filter(Boolean));
    ids.add(tooltipId);
    control.setAttribute("aria-describedby", [...ids].join(" "));

    return () => {
      if (previous) {
        control.setAttribute("aria-describedby", previous);
      } else {
        control.removeAttribute("aria-describedby");
      }
    };
  });

  $effect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") hide();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });
</script>

<span
  class="tooltip"
  role="presentation"
  bind:this={triggerEl}
  onmouseenter={scheduleOpen}
  onmouseleave={hide}
  onfocusin={scheduleOpen}
  onfocusout={onFocusOut}
>
  {@render children()}

  {#if open}
    <span class="tooltip__bubble" bind:this={bubbleEl} id={tooltipId} role="tooltip" use:enter>
      {content}
    </span>
  {/if}
</span>

<style>
  .tooltip {
    display: inline-flex;
    align-items: center;
    min-width: 0;
  }

  .tooltip__bubble {
    position: fixed;
    top: var(--popover-offscreen);
    left: var(--popover-offscreen);
    z-index: var(--z-tooltip);
    max-width: var(--tooltip-max-width);
    padding: var(--tooltip-padding-y) var(--tooltip-padding-x);
    border-radius: var(--radius-sm);
    background: var(--color-tooltip-bg);
    color: var(--color-tooltip-text);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
    pointer-events: none;
    box-shadow: var(--shadow-2);
  }
</style>

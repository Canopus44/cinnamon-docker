<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  type Props = {
    items: T[];
    rowHeight: number;
    row: Snippet<[T, number]>;
    overscan?: number;
    label?: string;
  };

  let { items, rowHeight, row, overscan = 5, label = "Lista" }: Props = $props();

  let container = $state<HTMLDivElement | null>(null);
  let scrollTop = $state(0);
  let viewportHeight = $state(0);

  const start = $derived(Math.max(0, Math.floor(scrollTop / rowHeight) - overscan));
  const visibleCount = $derived(Math.ceil(viewportHeight / rowHeight) + overscan * 2);
  const end = $derived(Math.min(items.length, start + visibleCount));
  const visible = $derived(items.slice(start, end));
  const topOffset = $derived(start * rowHeight);
  const bottomOffset = $derived(
    Math.max(0, items.length * rowHeight - topOffset - visible.length * rowHeight),
  );

  function onScroll(event: Event) {
    scrollTop = (event.currentTarget as HTMLDivElement).scrollTop;
  }

  $effect(() => {
    const element = container;
    if (!element) return;

    viewportHeight = element.clientHeight;
    const observer = new ResizeObserver(() => {
      viewportHeight = element.clientHeight;
    });
    observer.observe(element);

    return () => observer.disconnect();
  });
</script>

<div
  class="virtual-list"
  bind:this={container}
  role="grid"
  aria-label={label}
  aria-rowcount={items.length}
  aria-colcount="1"
  tabindex="0"
  onscroll={onScroll}
>
  <div class="virtual-list__spacer" style:height={`${topOffset}px`}></div>

  {#each visible as item, index (start + index)}
    <div class="virtual-list__row" role="row" style:height={`${rowHeight}px`}>
      <div class="virtual-list__cell" role="gridcell">
        {@render row(item, start + index)}
      </div>
    </div>
  {/each}

  <div class="virtual-list__spacer" style:height={`${bottomOffset}px`}></div>
</div>

<style>
  .virtual-list {
    height: 100%;
    min-height: 0;
    overflow: auto;
    outline: none;
  }

  .virtual-list:focus-visible {
    outline: var(--focus-ring-width) solid var(--focus-ring-color);
    outline-offset: calc(var(--focus-ring-offset) * -1);
  }

  .virtual-list__row {
    display: flex;
    align-items: center;
    padding: 0 var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .virtual-list__row:hover {
    background: var(--color-surface-2);
  }

  .virtual-list__cell {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-width: 0;
  }
</style>

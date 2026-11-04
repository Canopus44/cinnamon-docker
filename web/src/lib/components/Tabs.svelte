<script lang="ts">
  import { tick } from "svelte";
  import type { Snippet } from "svelte";

  export type TabItem = {
    id: string;
    label: string;
  };

  type Props = {
    label: string;
    tabs: TabItem[];
    value?: string;
    panel?: Snippet<[string]>;
    onchange?: (value: string) => void;
  };

  let {
    label,
    tabs,
    value = $bindable(tabs[0]?.id ?? ""),
    panel,
    onchange,
  }: Props = $props();

  let list = $state<HTMLDivElement | null>(null);
  let underlineLeft = $state(0);
  let underlineWidth = $state(0);

  $effect(() => {
    const activeId = value;
    const element = list;
    if (!element) return;

    const measure = () => {
      const active = element.querySelector<HTMLElement>(
        `[data-tab-id="${CSS.escape(activeId)}"]`,
      );
      if (!active) {
        underlineWidth = 0;
        return;
      }
      const listRect = element.getBoundingClientRect();
      const activeRect = active.getBoundingClientRect();
      underlineLeft = activeRect.left - listRect.left + element.scrollLeft;
      underlineWidth = activeRect.width;
    };

    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    window.addEventListener("resize", measure);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", measure);
    };
  });

  function select(tab: TabItem) {
    value = tab.id;
    onchange?.(value);
  }

  async function onKeydown(event: KeyboardEvent, index: number) {
    let next = index;

    switch (event.key) {
      case "ArrowRight":
        next = (index + 1) % tabs.length;
        break;
      case "ArrowLeft":
        next = (index - 1 + tabs.length) % tabs.length;
        break;
      case "Home":
        next = 0;
        break;
      case "End":
        next = tabs.length - 1;
        break;
      default:
        return;
    }

    event.preventDefault();
    const tab = tabs[next];
    if (!tab) return;
    select(tab);
    await tick();
    list?.querySelectorAll<HTMLButtonElement>('[role="tab"]')[next]?.focus();
  }
</script>

<div class="tabs">
  <div class="tabs__list" bind:this={list} role="tablist" aria-label={label}>
    {#each tabs as tab, index (tab.id)}
      <button
        type="button"
        class="tabs__tab"
        role="tab"
        id={`tab-${tab.id}`}
        data-tab-id={tab.id}
        aria-selected={tab.id === value}
        aria-controls={`panel-${tab.id}`}
        tabindex={tab.id === value ? 0 : -1}
        onclick={() => select(tab)}
        onkeydown={(event) => onKeydown(event, index)}
      >
        {tab.label}
      </button>
    {/each}
    <span
      class="tabs__underline"
      aria-hidden="true"
      style:transform={`translateX(${underlineLeft}px)`}
      style:width={`${underlineWidth}px`}
    ></span>
  </div>

  <div
    class="tabs__panel"
    role="tabpanel"
    id={`panel-${value}`}
    aria-labelledby={`tab-${value}`}
    tabindex="0"
  >
    {#if panel}
      {@render panel(value)}
    {/if}
  </div>
</div>

<style>
  .tabs {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .tabs__list {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-4);
    border-bottom: var(--border-width) solid var(--color-border);
  }

  .tabs__tab {
    height: var(--control-height-lg);
    padding: 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    transition: color var(--duration-fast) var(--ease-standard);
  }

  .tabs__tab:hover {
    color: var(--color-text);
  }

  .tabs__tab[aria-selected="true"] {
    color: var(--color-text);
  }

  .tabs__underline {
    position: absolute;
    bottom: calc(var(--border-width) * -1);
    left: 0;
    height: var(--tabs-underline-height);
    border-radius: var(--radius-full);
    background: var(--color-accent);
    transition:
      transform var(--duration-base) var(--ease-standard),
      width var(--duration-base) var(--ease-standard);
  }

  .tabs__panel {
    min-height: 0;
  }
</style>

<script lang="ts">
  import { tick } from "svelte";

  export type SegmentOption = {
    value: string;
    label: string;
    disabled?: boolean;
  };

  type Props = {
    label: string;
    options: SegmentOption[];
    value?: string;
    disabled?: boolean;
    onchange?: (value: string) => void;
  };

  let { label, options, value = $bindable(""), disabled = false, onchange }: Props = $props();

  let group = $state<HTMLDivElement | null>(null);

  function select(option: SegmentOption) {
    if (option.disabled || disabled) return;
    value = option.value;
    onchange?.(value);
  }

  async function move(event: KeyboardEvent, index: number, direction: 1 | -1) {
    event.preventDefault();
    let next = index;
    for (let step = 0; step < options.length; step += 1) {
      next = (next + direction + options.length) % options.length;
      if (!options[next]?.disabled) break;
    }
    const option = options[next];
    if (!option) return;
    select(option);
    await tick();
    group?.querySelectorAll<HTMLButtonElement>('[role="radio"]')[next]?.focus();
  }

  async function jump(event: KeyboardEvent, position: "first" | "last") {
    event.preventDefault();
    const index =
      position === "first" ? options.findIndex((option) => !option.disabled) : findLastEnabled();
    const option = options[index];
    if (!option) return;
    select(option);
    await tick();
    group?.querySelectorAll<HTMLButtonElement>('[role="radio"]')[index]?.focus();
  }

  function findLastEnabled(): number {
    for (let index = options.length - 1; index >= 0; index -= 1) {
      if (!options[index]?.disabled) return index;
    }
    return -1;
  }

  function onKeydown(event: KeyboardEvent, index: number) {
    switch (event.key) {
      case "ArrowRight":
      case "ArrowDown":
        void move(event, index, 1);
        break;
      case "ArrowLeft":
      case "ArrowUp":
        void move(event, index, -1);
        break;
      case "Home":
        void jump(event, "first");
        break;
      case "End":
        void jump(event, "last");
        break;
    }
  }
</script>

<div class="segmented" bind:this={group} role="radiogroup" aria-label={label}>
  {#each options as option, index (option.value)}
    <button
      type="button"
      class="segmented__option"
      role="radio"
      aria-checked={option.value === value}
      tabindex={option.value === value ? 0 : -1}
      disabled={disabled || option.disabled}
      onclick={() => select(option)}
      onkeydown={(event) => onKeydown(event, index)}
    >
      {option.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-1);
  }

  .segmented__option {
    height: var(--control-height-sm);
    padding: 0 var(--control-padding-x-sm);
    border-radius: var(--radius-sm);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard);
  }

  .segmented__option:hover:not(:disabled) {
    color: var(--color-text);
  }

  .segmented__option[aria-checked="true"] {
    background: var(--color-surface-2);
    color: var(--color-text);
  }

  .segmented__option:disabled {
    opacity: var(--opacity-disabled);
  }
</style>

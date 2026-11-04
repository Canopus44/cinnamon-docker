<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    label: string;
    title: string;
    disabled?: boolean;
    onclick?: (event: MouseEvent) => void;
    children: Snippet;
  };

  let { label, title, disabled = false, onclick, children }: Props = $props();
</script>

<button
  type="button"
  class="icon-button"
  aria-label={label}
  {title}
  {disabled}
  {onclick}
>
  {@render children()}
</button>

<style>
  .icon-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--icon-button-size);
    height: var(--icon-button-size);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-sm);
    color: var(--color-text-muted);
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard),
      transform var(--duration-instant) var(--ease-out);
  }

  .icon-button:hover:not(:disabled) {
    background: var(--color-surface-3);
    color: var(--color-text);
  }

  .icon-button:active:not(:disabled) {
    transform: translateY(var(--press-offset));
  }

  .icon-button:disabled {
    opacity: var(--opacity-disabled);
  }
</style>

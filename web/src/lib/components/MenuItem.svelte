<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    children?: Snippet;
    onclick?: (event: MouseEvent) => void;
    icon?: Snippet;
    disabled?: boolean;
    destructive?: boolean;
    separator?: boolean;
  };

  let {
    children,
    onclick,
    icon,
    disabled = false,
    destructive = false,
    separator = false,
  }: Props = $props();
</script>

{#if separator}
  <div class="menu-item__separator" role="separator"></div>
{:else}
  <button
    type="button"
    class="menu-item"
    class:menu-item--destructive={destructive}
    role="menuitem"
    tabindex="-1"
    {disabled}
    {onclick}
  >
    {#if icon}
      <span class="menu-item__icon" aria-hidden="true">{@render icon()}</span>
    {/if}
    {#if children}
      <span class="menu-item__label">{@render children()}</span>
    {/if}
  </button>
{/if}

<style>
  .menu-item {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    width: 100%;
    height: var(--menu-item-height);
    padding: 0 var(--menu-item-padding-x);
    border-radius: var(--radius-sm);
    color: var(--color-text);
    font-size: var(--text-sm);
    text-align: left;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard);
  }

  .menu-item:hover:not(:disabled),
  .menu-item:focus-visible {
    background: var(--color-surface-3);
  }

  .menu-item:disabled {
    opacity: var(--opacity-disabled);
  }

  .menu-item--destructive {
    color: var(--color-danger-ink);
  }

  .menu-item__icon {
    display: inline-flex;
    align-items: center;
    color: var(--color-text-muted);
  }

  .menu-item--destructive .menu-item__icon {
    color: var(--color-danger-ink);
  }

  .menu-item__label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .menu-item__separator {
    height: var(--border-width);
    margin: var(--space-1) var(--menu-item-padding-x);
    background: var(--color-border);
  }
</style>

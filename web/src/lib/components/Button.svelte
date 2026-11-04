<script lang="ts">
  import type { Snippet } from "svelte";

  type Variant = "primary" | "secondary" | "ghost" | "danger";
  type Size = "sm" | "md";

  type Props = {
    variant?: Variant;
    size?: Size;
    loading?: boolean;
    disabled?: boolean;
    type?: "button" | "submit" | "reset";
    onclick?: (event: MouseEvent) => void;
    icon?: Snippet;
    children: Snippet;
    title?: string;
    ariaLabel?: string;
  };

  let {
    variant = "secondary",
    size = "md",
    loading = false,
    disabled = false,
    type = "button",
    onclick,
    icon,
    children,
    title,
    ariaLabel,
  }: Props = $props();

  const isDisabled = $derived(disabled || loading);
</script>

<button
  {type}
  class="btn btn--{variant} btn--{size}"
  class:btn--loading={loading}
  disabled={isDisabled}
  aria-busy={loading ? "true" : undefined}
  aria-label={ariaLabel}
  {title}
  {onclick}
>
  {#if loading}
    <span class="btn__spinner" aria-hidden="true"></span>
  {:else if icon}
    <span class="btn__icon" aria-hidden="true">{@render icon()}</span>
  {/if}
  <span class="btn__label">{@render children()}</span>
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--control-gap-tight);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-sm);
    font-weight: var(--weight-medium);
    line-height: var(--leading-sm);
    white-space: nowrap;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      border-color var(--duration-fast) var(--ease-standard),
      color var(--duration-fast) var(--ease-standard),
      transform var(--duration-instant) var(--ease-out);
  }

  .btn--sm {
    height: var(--control-height-sm);
    padding: 0 var(--control-padding-x-sm);
    font-size: var(--text-sm);
  }

  .btn--md {
    height: var(--control-height-md);
    padding: 0 var(--control-padding-x-md);
    font-size: var(--text-base);
  }

  .btn:active:not(:disabled) {
    transform: translateY(var(--press-offset));
  }

  .btn:disabled {
    opacity: var(--opacity-disabled);
  }

  .btn--primary {
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .btn--primary:hover:not(:disabled) {
    background: var(--color-accent-hover);
  }

  .btn--primary:active:not(:disabled) {
    background: var(--color-accent-active);
  }

  .btn--secondary {
    background: var(--color-surface-2);
    border-color: var(--color-border);
    color: var(--color-text);
  }

  .btn--secondary:hover:not(:disabled) {
    background: var(--color-surface-3);
    border-color: var(--color-border-strong);
  }

  .btn--secondary:active:not(:disabled) {
    background: var(--color-surface-3);
  }

  .btn--ghost {
    color: var(--color-text-muted);
  }

  .btn--ghost:hover:not(:disabled) {
    background: var(--color-surface-3);
    color: var(--color-text);
  }

  .btn--ghost:active:not(:disabled) {
    background: var(--color-surface-3);
  }

  .btn--danger {
    background: var(--color-danger-strong);
    color: var(--color-on-accent);
  }

  .btn--danger:hover:not(:disabled) {
    background: var(--color-danger-hover);
  }

  .btn--danger:active:not(:disabled) {
    background: var(--color-danger-active);
  }

  .btn--loading {
    cursor: progress;
  }

  .btn__icon {
    display: inline-flex;
    align-items: center;
  }

  .btn__spinner {
    width: var(--spinner-size-sm);
    height: var(--spinner-size-sm);
    border: var(--spinner-border-width) solid currentColor;
    border-inline-end-color: transparent;
    border-radius: var(--radius-full);
    animation: btn-spin var(--duration-slow) linear infinite;
  }

  @keyframes btn-spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .btn__spinner {
      animation: none;
      opacity: var(--opacity-disabled);
    }
  }
</style>

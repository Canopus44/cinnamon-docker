<script lang="ts">
  import type { Snippet } from "svelte";

  type Variant = "neutral" | "info" | "success" | "warning" | "danger";

  type Props = {
    variant?: Variant;
    title?: string;
    icon?: Snippet;
    children: Snippet;
  };

  let { variant = "neutral", title, icon, children }: Props = $props();
</script>

<span class="badge badge--{variant}" {title}>
  {#if icon}
    <span class="badge__icon" aria-hidden="true">{@render icon()}</span>
  {/if}
  <span class="badge__label">{@render children()}</span>
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--badge-gap);
    height: var(--badge-height-sm);
    padding: 0 var(--badge-padding-x);
    border-radius: var(--radius-full);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    line-height: var(--leading-xs);
    white-space: nowrap;
  }

  .badge__icon {
    display: inline-flex;
    align-items: center;
  }

  .badge--neutral {
    background: var(--color-neutral-soft);
    color: var(--color-neutral-ink);
  }

  .badge--info {
    background: var(--color-info-soft);
    color: var(--color-info-ink);
  }

  .badge--success {
    background: var(--color-running-soft);
    color: var(--color-running-ink);
  }

  .badge--warning {
    background: var(--color-warning-soft);
    color: var(--color-warning-ink);
  }

  .badge--danger {
    background: var(--color-danger-soft);
    color: var(--color-danger-ink);
  }
</style>

<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    icon: Snippet;
    title: string;
    description: string;
    action?: Snippet;
  };

  let { icon, title, description, action }: Props = $props();
</script>

<div class="empty-state">
  <span class="empty-state__icon" aria-hidden="true">{@render icon()}</span>
  <h2 class="empty-state__title">{title}</h2>
  <p class="empty-state__description">{description}</p>
  {#if action}
    <div class="empty-state__action">{@render action()}</div>
  {/if}
</div>

<style>
  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    padding: var(--space-10) var(--space-6);
    text-align: center;
  }

  .empty-state__icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--space-10);
    height: var(--space-10);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-2);
    color: var(--color-text-subtle);
  }

  .empty-state__title {
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--leading-md);
  }

  .empty-state__description {
    max-width: var(--layout-panel-width);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .empty-state__action {
    margin-top: var(--space-2);
  }
</style>

<script lang="ts">
  import { TriangleAlert } from "lucide-svelte";
  import type { Snippet } from "svelte";

  type Props = {
    title: string;
    message: string;
    details?: string;
    action?: Snippet;
  };

  let { title, message, details, action }: Props = $props();
</script>

<div class="error-state" role="alert">
  <span class="error-state__icon" aria-hidden="true">
    <TriangleAlert class="icon icon--lg" />
  </span>
  <h2 class="error-state__title">{title}</h2>
  <p class="error-state__message">{message}</p>
  {#if action}
    <div class="error-state__action">{@render action()}</div>
  {/if}
  {#if details}
    <details class="error-state__details">
      <summary>Detalles técnicos</summary>
      <pre class="mono error-state__code">{details}</pre>
    </details>
  {/if}
</div>

<style>
  .error-state {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .error-state__icon {
    display: inline-flex;
    color: var(--color-danger-ink);
  }

  .error-state__title {
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    line-height: var(--leading-md);
  }

  .error-state__message {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .error-state__action {
    margin-top: var(--space-2);
  }

  .error-state__details {
    margin-top: var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--text-xs);
  }

  .error-state__details summary {
    cursor: pointer;
  }

  .error-state__code {
    margin-top: var(--space-2);
    padding: var(--space-3);
    overflow: auto;
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
    color: var(--color-text);
    white-space: pre-wrap;
    word-break: break-word;
  }
</style>

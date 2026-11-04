<script lang="ts">
  import type { JsonValue } from "../../api/types";

  type Props = {
    value: JsonValue;
  };

  let { value }: Props = $props();

  function isContainer(entry: JsonValue): entry is Record<string, JsonValue> | JsonValue[] {
    return typeof entry === "object" && entry !== null;
  }

  function pairsOf(entry: Record<string, JsonValue> | JsonValue[]): [string, JsonValue][] {
    return Array.isArray(entry)
      ? entry.map((item, index) => [String(index), item])
      : Object.entries(entry);
  }

  function scalar(entry: JsonValue): string {
    if (entry === null) return "null";
    if (typeof entry === "string") return `"${entry}"`;
    return String(entry);
  }
</script>

{#snippet node(entry: JsonValue, level: number)}
  {#if isContainer(entry)}
    {@const pairs = pairsOf(entry)}
    {#if pairs.length === 0}
      <span class="json__scalar">{Array.isArray(entry) ? "[]" : "{}"}</span>
    {:else}
      <details class="json" open={level === 0}>
        <summary class="json__summary">
          {Array.isArray(entry) ? `Array (${pairs.length})` : `Objeto (${pairs.length})`}
        </summary>
        <dl class="json__children">
          {#each pairs as [key, child] (key)}
            <dt class="json__key">{key}</dt>
            <dd class="json__value">{@render node(child, level + 1)}</dd>
          {/each}
        </dl>
      </details>
    {/if}
  {:else}
    <span class="json__scalar">{scalar(entry)}</span>
  {/if}
{/snippet}

<div class="json-tree">{@render node(value, 0)}</div>

<style>
  .json-tree {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .json {
    display: block;
  }

  .json__summary {
    cursor: pointer;
    color: var(--color-text-subtle);
    user-select: none;
  }

  .json__summary:hover {
    color: var(--color-text);
  }

  .json__children {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
    margin: var(--space-1) 0 0 var(--space-2);
    padding-left: var(--space-3);
    border-left: var(--border-width) solid var(--color-border);
  }

  .json__key {
    color: var(--color-info-ink);
    font-family: var(--font-mono);
  }

  .json__value {
    min-width: 0;
  }

  .json__scalar {
    color: var(--color-text);
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
</style>

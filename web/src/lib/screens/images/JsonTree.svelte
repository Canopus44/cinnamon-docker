<script lang="ts">
  import type { JsonValue } from "../../api/types";

  type Props = {
    value: JsonValue;
    name?: string;
    depth?: number;
    query?: string;
  };

  let { value, name, depth = 0, query = "" }: Props = $props();

  function isContainer(entry: JsonValue): entry is JsonValue[] | { [key: string]: JsonValue } {
    return typeof entry === "object" && entry !== null;
  }

  function entriesOf(entry: JsonValue): Array<[string, JsonValue]> {
    if (Array.isArray(entry)) return entry.map((item, index) => [String(index), item]);
    if (isContainer(entry)) return Object.entries(entry);
    return [];
  }

  function kindOf(entry: JsonValue): string {
    if (entry === null) return "null";
    if (Array.isArray(entry)) return "array";
    return typeof entry;
  }

  function textOf(entry: JsonValue): string {
    if (typeof entry === "string") return JSON.stringify(entry);
    if (entry === null) return "null";
    if (typeof entry === "object") return Array.isArray(entry) ? "[]" : "{}";
    return String(entry);
  }

  function primitiveText(entry: JsonValue): string {
    return typeof entry === "string" ? entry : textOf(entry);
  }

  function keyMatches(key: string | undefined, needle: string): boolean {
    return key !== undefined && needle !== "" && key.toLowerCase().includes(needle);
  }

  function subtreeMatches(entry: JsonValue, needle: string): boolean {
    if (needle === "") return false;
    if (Array.isArray(entry)) return entry.some((item) => subtreeMatches(item, needle));
    if (isContainer(entry)) {
      return Object.entries(entry).some(
        ([key, item]) => key.toLowerCase().includes(needle) || subtreeMatches(item, needle),
      );
    }
    return primitiveText(entry).toLowerCase().includes(needle);
  }

  const needle = $derived(query.trim().toLowerCase());
</script>

{#snippet node(entry: JsonValue, key: string | undefined, level: number)}
  {@const entries = entriesOf(entry)}
  {@const expandable = isContainer(entry) && entries.length > 0}
  {@const summary = Array.isArray(entry) ? `[${entries.length}]` : `{${entries.length}}`}
  {@const matches =
    needle !== "" && (keyMatches(key, needle) || subtreeMatches(entry, needle))}
  {@const open = needle === "" ? level === 0 : matches}
  {@const kind = kindOf(entry)}
  {@const matchedSelf =
    needle !== "" &&
    (keyMatches(key, needle) ||
      (!isContainer(entry) && primitiveText(entry).toLowerCase().includes(needle)))}

  <div class="json" class:json--match={matchedSelf}>
    {#if expandable}
      <details class="json__details" open={open}>
        <summary class="json__summary">
          {#if key}<span class="json__key">{key}</span><span class="json__punct">:</span>{/if}
          <span class="json__summary-text">{summary}</span>
        </summary>

        <ul class="json__children">
          {#each entries as [childKey, child] (childKey)}
            <li>
              {@render node(child, childKey, level + 1)}
            </li>
          {/each}
        </ul>
      </details>
    {:else}
      <div class="json__leaf">
        {#if key}<span class="json__key">{key}</span><span class="json__punct">:</span>{/if}
        <span class="json__value json__value--{kind}">{textOf(entry)}</span>
      </div>
    {/if}
  </div>
{/snippet}

{@render node(value, name, depth)}

<style>
  .json {
    min-width: 0;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .json__details {
    display: block;
  }

  .json__summary {
    display: flex;
    align-items: baseline;
    gap: var(--space-1);
    max-width: 100%;
    padding: var(--space-1) 0;
    color: var(--color-text);
    cursor: pointer;
    user-select: none;
    word-break: break-word;
  }

  .json__summary:hover {
    background: var(--color-surface-2);
  }

  .json__children {
    margin: 0;
    padding-left: var(--space-4);
    border-left: var(--border-width) solid var(--color-border);
    list-style: none;
  }

  .json__leaf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    padding: var(--space-1) 0;
    word-break: break-word;
  }

  .json__key {
    color: var(--color-info-ink);
  }

  .json__punct,
  .json__summary-text {
    color: var(--color-text-subtle);
  }

  .json__value--string {
    color: var(--color-running-ink);
  }

  .json__value--number {
    color: var(--color-warning-ink);
  }

  .json__value--boolean {
    color: var(--color-info-ink);
  }

  .json__value--null {
    color: var(--color-text-subtle);
  }

  .json__value--array,
  .json__value--object {
    color: var(--color-text-muted);
  }

  .json--match {
    border-radius: var(--radius-sm);
    background: var(--color-selected-bg);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-selected-border);
  }
</style>

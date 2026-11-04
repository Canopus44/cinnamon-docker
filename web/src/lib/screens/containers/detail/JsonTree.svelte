<script lang="ts">
  import { ChevronRight } from "lucide-svelte";
  import type { JsonValue } from "../../../api/types";
  import JsonTree from "./JsonTree.svelte";

  type Props = {
    value: JsonValue;
    name?: string;
    depth?: number;
    query?: string;
  };

  let { value, name, depth = 0, query = "" }: Props = $props();

  function isContainer(value: JsonValue): value is JsonValue[] | { [key: string]: JsonValue } {
    return typeof value === "object" && value !== null;
  }

  function entriesOf(value: JsonValue): Array<[string, JsonValue]> {
    if (Array.isArray(value)) return value.map((item, index) => [String(index), item]);
    if (isContainer(value)) return Object.entries(value);
    return [];
  }

  function valueType(value: JsonValue): string {
    if (value === null) return "null";
    if (Array.isArray(value)) return "array";
    return typeof value;
  }

  function textOf(value: JsonValue): string {
    if (typeof value === "string") return JSON.stringify(value);
    if (value === null) return "null";
    if (typeof value === "object") return Array.isArray(value) ? "[]" : "{}";
    return String(value);
  }

  function primitiveText(value: JsonValue): string {
    return typeof value === "string" ? value : textOf(value);
  }

  function subtreeMatches(value: JsonValue, needle: string): boolean {
    if (needle === "") return false;
    if (Array.isArray(value)) return value.some((item) => subtreeMatches(item, needle));
    if (isContainer(value)) {
      return Object.entries(value).some(
        ([key, item]) => key.toLowerCase().includes(needle) || subtreeMatches(item, needle),
      );
    }
    return primitiveText(value).toLowerCase().includes(needle);
  }

  const needle = $derived(query.trim().toLowerCase());
  const entries = $derived(entriesOf(value));
  const expandable = $derived(!Array.isArray(value) && isContainer(value) && entries.length > 0);
  const arrayExpandable = $derived(Array.isArray(value) && entries.length > 0);
  const children = $derived(expandable || arrayExpandable ? entries : []);
  const summary = $derived(Array.isArray(value) ? `[${children.length}]` : `{${children.length}}`);
  const matches = $derived(
    needle !== "" &&
      ((name ? name.toLowerCase().includes(needle) : false) || subtreeMatches(value, needle)),
  );

  let manualOpen = $state<boolean | null>(null);
  const open = $derived(manualOpen ?? (matches || (needle === "" && depth < 1)));

  $effect(() => {
    needle;
    manualOpen = null;
  });

  const kind = $derived(valueType(value));
  const matchedSelf = $derived(
    needle !== "" &&
      ((name ? name.toLowerCase().includes(needle) : false) ||
        (!isContainer(value) && primitiveText(value).toLowerCase().includes(needle))),
  );
</script>

<div class="json" class:json--match={matchedSelf}>
  {#if children.length > 0}
    <button
      type="button"
      class="json__toggle"
      aria-expanded={open}
      onclick={() => (manualOpen = !open)}
    >
      <span class="json__chevron" class:json__chevron--open={open} aria-hidden="true">
        <ChevronRight class="icon icon--xs" />
      </span>
      {#if name}<span class="json__key">{name}</span><span class="json__punct">:</span>{/if}
      <span class="json__summary">{summary}</span>
    </button>

    {#if open}
      <ul class="json__children">
        {#each children as [key, child] (key)}
          <li>
            <JsonTree value={child} name={key} depth={depth + 1} query={query} />
          </li>
        {/each}
      </ul>
    {/if}
  {:else}
    <div class="json__leaf">
      {#if name}<span class="json__key">{name}</span><span class="json__punct">:</span>{/if}
      <span class="json__value json__value--{kind}">{textOf(value)}</span>
    </div>
  {/if}
</div>

<style>
  .json {
    min-width: 0;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .json__toggle {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    max-width: 100%;
    padding: var(--space-1) 0;
    color: var(--color-text);
    text-align: left;
    word-break: break-word;
  }

  .json__toggle:hover {
    background: var(--color-surface-2);
  }

  .json__chevron {
    display: inline-flex;
    color: var(--color-text-subtle);
    transition: transform var(--duration-fast) var(--ease-standard);
  }

  .json__chevron--open {
    transform: rotate(90deg);
  }

  .json__children {
    padding-left: var(--space-4);
    border-left: var(--border-width) solid var(--color-border);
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
  .json__summary {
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

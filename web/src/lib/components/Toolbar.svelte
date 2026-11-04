<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    search?: Snippet;
    filters?: Snippet;
    actions?: Snippet;
    children?: Snippet;
  };

  let { search, filters, actions, children }: Props = $props();
</script>

<div class="toolbar">
  {#if search}
    <div class="toolbar__search">{@render search()}</div>
  {/if}

  {#if filters}
    <div class="toolbar__filters">{@render filters()}</div>
  {/if}

  {#if children}
    <div class="toolbar__extra">{@render children()}</div>
  {/if}

  {#if actions}
    <div class="toolbar__actions">{@render actions()}</div>
  {/if}
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    flex-wrap: wrap;
    min-width: 0;
  }

  .toolbar__search {
    flex: 1 1 var(--toolbar-search-min-width);
    min-width: var(--toolbar-search-min-width);
    max-width: var(--layout-panel-width);
  }

  .toolbar__filters,
  .toolbar__extra,
  .toolbar__actions {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    flex-wrap: wrap;
    min-width: 0;
  }

  .toolbar__actions {
    margin-left: auto;
  }
</style>

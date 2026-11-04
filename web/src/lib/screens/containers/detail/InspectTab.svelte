<script lang="ts">
  import { Copy } from "lucide-svelte";
  import { containerInspect, normalizeError } from "../../../api/client";
  import type { AppError, JsonValue } from "../../../api/types";
  import Button from "../../../components/Button.svelte";
  import ErrorState from "../../../components/ErrorState.svelte";
  import SearchField from "../../../components/SearchField.svelte";
  import Skeleton from "../../../components/Skeleton.svelte";
  import Toolbar from "../../../components/Toolbar.svelte";
  import { toasts } from "../../../stores/toasts.svelte";
  import JsonTree from "./JsonTree.svelte";

  type Props = {
    containerId: string;
  };

  let { containerId }: Props = $props();

  let data = $state<JsonValue | null>(null);
  let loading = $state(false);
  let error = $state<AppError | null>(null);
  let query = $state("");
  let request = 0;

  async function load(id: string): Promise<void> {
    const current = ++request;
    loading = true;
    error = null;

    try {
      const next = await containerInspect(id);
      if (current !== request) return;
      data = next;
    } catch (caught) {
      if (current !== request) return;
      error = normalizeError(caught);
    } finally {
      if (current === request) loading = false;
    }
  }

  async function copyJson(): Promise<void> {
    if (data === null) return;

    try {
      await navigator.clipboard.writeText(JSON.stringify(data, null, 2));
      toasts.push({ kind: "success", title: "JSON copiado" });
    } catch {
      toasts.push({ kind: "error", title: "No se pudo copiar el JSON" });
    }
  }

  $effect(() => {
    void load(containerId);
  });
</script>

<div class="inspect">
  <Toolbar>
    {#snippet search()}
      <SearchField
        bind:value={query}
        label="Buscar claves o valores"
        placeholder="Buscar claves o valores"
      />
    {/snippet}

    {#snippet actions()}
      <Button size="sm" variant="secondary" disabled={data === null} onclick={() => void copyJson()}>
        {#snippet icon()}
          <Copy class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Copiar JSON
      </Button>
    {/snippet}
  </Toolbar>

  {#if loading && data === null}
    <div class="inspect__panel">
      <Skeleton rows={8} />
    </div>
  {:else if error}
    <ErrorState
      title="No se pudo inspeccionar el contenedor"
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button variant="secondary" onclick={() => void load(containerId)}>Reintentar</Button>
      {/snippet}
    </ErrorState>
  {:else if data !== null}
    <div class="inspect__panel">
      <JsonTree value={data} query={query} />
    </div>
  {/if}
</div>

<style>
  .inspect {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .inspect__panel {
    max-height: 65vh;
    padding: var(--space-3);
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }
</style>

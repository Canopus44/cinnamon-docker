<script lang="ts">
  import { ArrowLeft } from "lucide-svelte";
  import { containerInspect, normalizeError } from "../api/client";
  import type { AppError, JsonValue } from "../api/types";
  import Button from "../components/Button.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";

  let name = $state<string | null>(null);
  let loading = $state(false);
  let error = $state<AppError | null>(null);
  let request = 0;

  const id = $derived(router.route.id ?? "");
  const title = $derived(name ?? id);
  const errorTitle = $derived(
    error?.code === "notFound" ? "El contenedor no existe" : "No se pudo abrir el contenedor",
  );

  function inspectedName(value: JsonValue): string | null {
    if (typeof value !== "object" || value === null || Array.isArray(value)) return null;
    const record = value as Record<string, JsonValue>;
    const raw = record.name ?? record.Name;
    return typeof raw === "string" && raw.length > 0 ? raw.replace(/^\//, "") : null;
  }

  async function load(containerId: string): Promise<void> {
    const current = ++request;
    loading = true;
    error = null;

    try {
      const data = await containerInspect(containerId);
      if (current !== request) return;
      name = inspectedName(data);
    } catch (caught) {
      if (current !== request) return;
      error = normalizeError(caught);
    } finally {
      if (current === request) loading = false;
    }
  }

  $effect(() => {
    const containerId = router.route.id;
    if (!containerId) return;
    if (!daemon.isRunning) {
      loading = false;
      return;
    }
    void load(containerId);
  });
</script>

{#if !daemon.isRunning && daemon.status !== null}
  <DaemonOffScreen />
{:else}
  <PageHeader
    {title}
    breadcrumb={[
      { label: "Contenedores", href: "#/containers" },
      { label: title || "Contenedor" },
    ]}
  >
    {#snippet actions()}
      <Button size="sm" variant="secondary" onclick={() => router.back()}>
        {#snippet icon()}
          <ArrowLeft class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Volver
      </Button>
    {/snippet}
  </PageHeader>

  {#if loading || daemon.status === null}
    <div class="panel">
      <Skeleton rows={5} />
    </div>
  {:else if error}
    <ErrorState
      title={errorTitle}
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button variant="secondary" onclick={() => void load(id)}>Reintentar</Button>
      {/snippet}
    </ErrorState>
  {:else}
    <div class="detail">
      <p class="detail__meta mono">{id}</p>
      {#if router.route.tab}
        <p class="detail__meta">Pestaña solicitada: {router.route.tab}</p>
      {/if}
    </div>
  {/if}
{/if}

<style>
  .panel {
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .detail {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-top: var(--space-4);
  }

  .detail__meta {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }
</style>

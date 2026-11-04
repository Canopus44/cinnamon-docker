<script lang="ts">
  import { ArrowLeft } from "lucide-svelte";
  import { normalizeError, volumeInspect } from "../api/client";
  import type { AppError } from "../api/types";
  import Button from "../components/Button.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import { router } from "../router/router.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import DaemonOffScreen from "./DaemonOffScreen.svelte";

  let loading = $state(false);
  let error = $state<AppError | null>(null);
  let request = 0;

  const name = $derived(router.route.id ?? "");
  const errorTitle = $derived(
    error?.code === "notFound" ? "El volumen no existe" : "No se pudo abrir el volumen",
  );

  async function load(volumeName: string): Promise<void> {
    const current = ++request;
    loading = true;
    error = null;

    try {
      await volumeInspect(volumeName);
    } catch (caught) {
      if (current !== request) return;
      error = normalizeError(caught);
    } finally {
      if (current === request) loading = false;
    }
  }

  $effect(() => {
    const volumeName = router.route.id;
    if (!volumeName) return;
    if (!daemon.isRunning) {
      loading = false;
      return;
    }
    void load(volumeName);
  });
</script>

{#if !daemon.isRunning && daemon.status !== null}
  <DaemonOffScreen />
{:else}
  <PageHeader
    title={name || "Volumen"}
    breadcrumb={[{ label: "Volúmenes", href: "#/volumes" }, { label: name || "Volumen" }]}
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
        <Button variant="secondary" onclick={() => void load(name)}>Reintentar</Button>
      {/snippet}
    </ErrorState>
  {:else}
    <p class="detail__meta mono">{name}</p>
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

  .detail__meta {
    margin-top: var(--space-4);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    word-break: break-all;
  }
</style>

<script lang="ts">
  import { onMount } from "svelte";
  import { appInfo, normalizeError } from "../api/client";
  import type { AppError, AppInfo } from "../api/types";
  import Button from "../components/Button.svelte";
  import ErrorState from "../components/ErrorState.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import Skeleton from "../components/Skeleton.svelte";
  import { daemon } from "../stores/daemon.svelte";

  const repository = "https://github.com/Canopus44/cinnamon-docker";

  let info = $state<AppInfo | null>(null);
  let error = $state<AppError | null>(null);
  let loading = $state(true);

  async function load(): Promise<void> {
    loading = true;
    error = null;
    try {
      info = await appInfo();
    } catch (caught) {
      error = normalizeError(caught);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });
</script>

<PageHeader title="Acerca de" subtitle="Datos del binario y del daemon de Docker." />

{#if loading}
  <div class="about__panel">
    <Skeleton rows={5} />
  </div>
{:else if error}
  <ErrorState title="No se pudo leer la información de la app" message={error.message}>
    {#snippet action()}
      <Button variant="secondary" onclick={() => void load()}>Reintentar</Button>
    {/snippet}
  </ErrorState>
{:else}
  <div class="about__panel">
    <dl class="about__facts">
      <div>
        <dt>Nombre</dt>
        <dd>{info?.name ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>Versión</dt>
        <dd class="mono">{info?.version ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>Tauri</dt>
        <dd class="mono">{info?.tauriVersion ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>Docker</dt>
        <dd class="mono">{daemon.status?.version ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>Licencia</dt>
        <dd>MIT</dd>
      </div>
      <div>
        <dt>Repositorio</dt>
        <dd>
          <a href={repository} target="_blank" rel="noreferrer">{repository}</a>
        </dd>
      </div>
    </dl>
  </div>
{/if}

<style>
  .about__panel {
    margin-top: var(--space-5);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .about__facts {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2) var(--space-5);
    font-size: var(--text-sm);
  }

  .about__facts > div {
    display: contents;
  }

  .about__facts dt {
    color: var(--color-text-subtle);
  }

  .about__facts dd {
    min-width: 0;
    overflow-wrap: anywhere;
  }

</style>

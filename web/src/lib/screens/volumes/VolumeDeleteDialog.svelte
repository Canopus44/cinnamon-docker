<script lang="ts">
  import { normalizeError, volumeRemove, volumeUsage } from "../../api/client";
  import type { AppError } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { toasts } from "../../stores/toasts.svelte";

  type Props = {
    open?: boolean;
    name: string | null;
    refCount?: number | null;
    onremoved?: () => void;
  };

  let { open = $bindable(false), name, refCount = null, onremoved }: Props = $props();

  let usedBy = $state<string[] | null>(null);
  let usageError = $state<AppError | null>(null);
  let error = $state<AppError | null>(null);
  let busy = $state(false);
  let forceArmed = $state(false);
  let request = 0;

  const inUse = $derived((usedBy?.length ?? 0) > 0 || (refCount ?? 0) > 0);
  const checking = $derived(usedBy === null && usageError === null);

  async function loadUsage(volumeName: string): Promise<void> {
    const current = ++request;
    usedBy = null;
    usageError = null;
    try {
      const result = await volumeUsage(volumeName);
      if (current !== request) return;
      usedBy = result;
    } catch (caught) {
      if (current !== request) return;
      usageError = normalizeError(caught);
    }
  }

  $effect(() => {
    const volumeName = open ? name : null;
    forceArmed = false;
    error = null;

    if (!volumeName) {
      usedBy = null;
      usageError = null;
      return;
    }

    void loadUsage(volumeName);
  });

  async function remove(force: boolean): Promise<void> {
    if (!name || busy) return;

    busy = true;
    error = null;

    try {
      await volumeRemove(name, force);
      toasts.push({
        kind: "success",
        title: force ? "Volumen eliminado a la fuerza" : "Volumen eliminado",
        message: name,
      });
      open = false;
      onremoved?.();
    } catch (caught) {
      const next = normalizeError(caught);
      error = next.code === "conflict" ? { ...next, message: "El volumen está en uso" } : next;
      if (next.code === "conflict") void loadUsage(name);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog bind:open title="Eliminar volumen" description={name ?? ""} {busy}>
  <div class="delete">
    {#if checking}
      <p class="delete__status">Comprobando si está en uso...</p>
    {:else if usedBy && usedBy.length > 0}
      <p class="delete__label">
        En uso por {usedBy.length} {usedBy.length === 1 ? "contenedor" : "contenedores"}:
      </p>
      <ul class="delete__list">
        {#each usedBy as container (container)}
          <li class="mono">{container}</li>
        {/each}
      </ul>
    {:else if inUse}
      <p class="delete__status">Docker indica que el volumen está en uso.</p>
    {:else}
      <p class="delete__status">No está en uso.</p>
    {/if}

    {#if usageError}
      <p class="delete__error" role="alert">
        No se pudo comprobar el uso: {usageError.message}
      </p>
    {/if}

    {#if forceArmed}
      <p class="delete__warning" role="alert">
        Si fuerzas la eliminación, los contenedores que usan este volumen pueden perder datos.
        Esta acción no se puede deshacer.
      </p>
    {/if}

    {#if error}
      <p class="delete__error" role="alert">{error.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    {#if forceArmed}
      <Button variant="secondary" disabled={busy} onclick={() => (forceArmed = false)}>
        Volver
      </Button>
      <Button variant="danger" loading={busy} onclick={() => void remove(true)}>
        Sí, forzar eliminación
      </Button>
    {:else}
      <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>
        Cancelar
      </Button>
      {#if inUse}
        <Button variant="danger" disabled={busy} onclick={() => (forceArmed = true)}>
          Forzar eliminación
        </Button>
      {:else}
        <Button
          variant="danger"
          loading={busy}
          disabled={checking}
          onclick={() => void remove(false)}
        >
          Eliminar
        </Button>
      {/if}
    {/if}
  {/snippet}
</Dialog>

<style>
  .delete {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .delete__status {
    color: var(--color-text-muted);
  }

  .delete__label {
    color: var(--color-text-muted);
  }

  .delete__list {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
    list-style: none;
  }

  .delete__error {
    color: var(--color-danger-ink);
  }

  .delete__warning {
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--color-warning-soft);
    color: var(--color-warning-ink);
  }
</style>

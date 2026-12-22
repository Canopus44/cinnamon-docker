<script lang="ts">
  import { normalizeError, systemPrune } from "../../api/client";
  import type { AppError, SystemPruneRequest } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { resources } from "../../stores/resources.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import { formatBytes } from "../../utils/format";

  type Props = {
    open?: boolean;
    onpruned?: () => void | Promise<void>;
  };

  let { open = $bindable(false), onpruned }: Props = $props();

  let containers = $state(false);
  let networks = $state(false);
  let buildCache = $state(false);
  let busy = $state(false);
  let error = $state<AppError | null>(null);

  const anySelected = $derived(containers || networks || buildCache);

  $effect(() => {
    if (open) {
      containers = false;
      networks = false;
      buildCache = false;
      error = null;
    }
  });

  async function prune(): Promise<void> {
    if (busy || !anySelected) return;

    busy = true;
    error = null;

    const request: SystemPruneRequest = { containers, networks, buildCache };
    try {
      const result = await systemPrune(request);
      const message =
        `Contenedores: ${result.containersDeleted.length}, ` +
        `redes: ${result.networksDeleted.length}, ` +
        `caché de build: ${result.buildCacheDeleted.length}. ` +
        `Espacio reclamado: ${formatBytes(result.spaceReclaimed)}.`;
      toasts.push({ kind: "success", title: "Limpieza completada", message });
      if (result.warnings.length > 0) {
        toasts.push({
          kind: "warning",
          title: "La limpieza terminó con avisos",
          message: result.warnings.join(" · "),
        });
      }
      await Promise.all([
        resources.refresh("containers"),
        resources.refresh("networks"),
      ]);
      await onpruned?.();
      open = false;
    } catch (caught) {
      error = normalizeError(caught);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  bind:open
  title="Limpiar recursos sin usar"
  description="Elimina los recursos sin usar seleccionados. Las imágenes y los volúmenes se limpian desde sus propias secciones."
  {busy}
>
  <div class="prune">
    <Checkbox label="Contenedores detenidos" bind:checked={containers} disabled={busy} />
    <Checkbox label="Redes sin usar" bind:checked={networks} disabled={busy} />
    <Checkbox label="Caché de build" bind:checked={buildCache} disabled={busy} />
    <p class="prune__warning">Esta acción no se puede deshacer.</p>
    {#if error}
      <div class="prune__error" role="alert">
        <p>{error.message}</p>
        {#if error.action}
          <p class="prune__detail mono">{error.action}</p>
        {/if}
      </div>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>Cancelar</Button>
    <Button
      variant="danger"
      loading={busy}
      disabled={!anySelected}
      onclick={() => void prune()}
    >Limpiar</Button>
  {/snippet}
</Dialog>

<style>
  .prune {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .prune__warning {
    color: var(--color-warning-ink);
  }

  .prune__error {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
    color: var(--color-danger-ink);
  }

  .prune__detail {
    font-size: var(--text-xs);
    overflow-wrap: anywhere;
  }
</style>

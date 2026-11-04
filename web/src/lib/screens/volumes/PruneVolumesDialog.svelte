<script lang="ts">
  import { normalizeError, volumesPrune } from "../../api/client";
  import type { AppError, VolumeDto } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import { formatBytes } from "../../utils/format";

  type Props = {
    open?: boolean;
    volumes: VolumeDto[];
    onpruned?: () => void;
  };

  let { open = $bindable(false), volumes, onpruned }: Props = $props();

  let busy = $state(false);
  let error = $state<AppError | null>(null);

  const unused = $derived(volumes.filter((volume) => volume.refCount === 0));
  const count = $derived(unused.length);
  const knownSize = $derived(unused.reduce((total, volume) => total + (volume.size ?? 0), 0));
  const hasUnknownSize = $derived(unused.some((volume) => volume.size === null));

  async function prune(): Promise<void> {
    if (busy || count === 0) return;

    busy = true;
    error = null;

    try {
      const result = await volumesPrune();
      const parts = [
        `${result.deleted.length} ${
          result.deleted.length === 1 ? "volumen eliminado" : "volúmenes eliminados"
        }`,
      ];
      if (result.spaceReclaimed > 0) parts.push(`${formatBytes(result.spaceReclaimed)} liberados`);
      toasts.push({
        kind: "success",
        title: "Volúmenes sin usar eliminados",
        message: parts.join(", "),
      });
      open = false;
      onpruned?.();
    } catch (caught) {
      error = normalizeError(caught);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  bind:open
  title="Limpiar volúmenes sin usar"
  description="Docker elimina los volúmenes que no usa ningún contenedor."
  {busy}
>
  <div class="prune">
    {#if count === 0}
      <p class="prune__status">No hay volúmenes sin usar.</p>
    {:else}
      <p class="prune__status">
        Se eliminarán {count} {count === 1 ? "volumen" : "volúmenes"} sin usar.
      </p>
      <dl class="prune__facts">
        <div>
          <dt>Espacio estimado</dt>
          <dd class="num">
            {knownSize > 0 ? formatBytes(knownSize) : "-"}
            {#if hasUnknownSize}
              <span class="prune__hint">(Docker no informa el tamaño de todos)</span>
            {/if}
          </dd>
        </div>
      </dl>
    {/if}

    {#if error}
      <p class="prune__error" role="alert">{error.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>Cancelar</Button>
    <Button variant="danger" loading={busy} disabled={count === 0} onclick={() => void prune()}>
      {count > 0 ? `Limpiar ${count}` : "Limpiar"}
    </Button>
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

  .prune__status {
    color: var(--color-text-muted);
  }

  .prune__facts {
    margin: 0;
  }

  .prune__facts dt {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .prune__facts dd {
    color: var(--color-text);
  }

  .prune__hint {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .prune__error {
    color: var(--color-danger-ink);
  }
</style>

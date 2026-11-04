<script lang="ts">
  import { normalizeError, imagesPrune } from "../../api/client";
  import type { AppError } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { resources } from "../../stores/resources.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import { formatBytes } from "../../utils/format";

  export type PruneMode = "dangling" | "unused";

  type Props = {
    open?: boolean;
    mode: PruneMode;
    onclose?: () => void;
    onpruned?: () => void;
  };

  let { open = $bindable(false), mode, onclose, onpruned }: Props = $props();

  let busy = $state(false);
  let error = $state<AppError | null>(null);

  const candidates = $derived(
    resources.images.filter((image) =>
      mode === "dangling" ? image.dangling : image.containers === 0,
    ),
  );
  const count = $derived(candidates.length);
  const estimated = $derived(candidates.reduce((total, image) => total + image.size, 0));

  const title = $derived(
    mode === "dangling" ? "Limpiar imágenes colgantes" : "Eliminar imágenes sin usar",
  );
  const description = $derived(
    mode === "dangling"
      ? "Docker elimina las imágenes colgantes que no usa ningún contenedor."
      : "Docker elimina las imágenes que no usa ningún contenedor.",
  );
  const emptyLabel = $derived(
    mode === "dangling" ? "No hay imágenes colgantes." : "No hay imágenes sin usar.",
  );
  const noun = $derived(mode === "dangling" ? "colgante" : "sin usar");

  $effect(() => {
    if (open) error = null;
  });

  async function prune(): Promise<void> {
    if (busy || count === 0) return;

    busy = true;
    error = null;

    try {
      const result = await imagesPrune(mode === "unused");
      const parts = [
        `${result.deleted.length} ${
          result.deleted.length === 1 ? "imagen eliminada" : "imágenes eliminadas"
        }`,
      ];
      if (result.spaceReclaimed > 0) {
        parts.push(`${formatBytes(result.spaceReclaimed)} liberados`);
      }
      toasts.push({
        kind: "success",
        title,
        message: parts.join(", "),
      });
      await resources.refresh("images");
      onpruned?.();
      open = false;
    } catch (caught) {
      error = normalizeError(caught);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog {title} {description} bind:open {busy} {onclose}>
  <div class="prune">
    {#if count === 0}
      <p class="prune__status">{emptyLabel}</p>
    {:else}
      <p class="prune__status">
        Se eliminarán {count}
        {count === 1 ? `imagen ${noun}` : `imágenes ${noun}`}.
      </p>
      <dl class="prune__facts">
        <div>
          <dt>Espacio estimado</dt>
          <dd class="num">{formatBytes(estimated)}</dd>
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
      {mode === "unused" ? "Eliminar" : "Limpiar"}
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

  .prune__error {
    color: var(--color-danger-ink);
  }
</style>

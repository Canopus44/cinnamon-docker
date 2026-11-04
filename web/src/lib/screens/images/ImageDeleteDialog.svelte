<script lang="ts">
  import { normalizeError, imageRemove } from "../../api/client";
  import type { AppError, ImageDto } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { resources } from "../../stores/resources.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import { imageReference, shortImageId } from "./format";

  type Props = {
    open?: boolean;
    images: ImageDto[];
    onclose?: () => void;
    onremoved?: () => void;
  };

  let { open = $bindable(false), images, onclose, onremoved }: Props = $props();

  type Failure = {
    image: ImageDto;
    error: AppError;
  };

  type Summary = {
    removed: number;
    failures: Failure[];
  };

  let busy = $state(false);
  let force = $state(false);
  let summary = $state<Summary | null>(null);
  let progress = $state<{ done: number; total: number } | null>(null);

  const count = $derived(images.length);
  const title = $derived(count === 1 ? "Eliminar imagen" : `Eliminar ${count} imágenes`);
  const hasUsage = $derived(
    images.some((image) => image.containers > 0 || image.usedBy.length > 0),
  );
  const blocked = $derived(hasUsage && !force);

  $effect(() => {
    if (!open) return;
    busy = false;
    force = false;
    summary = null;
    progress = null;
  });

  function usageLabel(image: ImageDto): string {
    const names = image.usedBy;
    if (names.length > 0) {
      return `En uso por ${names.length} ${names.length === 1 ? "contenedor" : "contenedores"}: ${names.join(", ")}`;
    }
    if (image.containers > 0) return "Docker indica que está en uso.";
    return "Sin uso.";
  }

  async function remove(): Promise<void> {
    if (busy || count === 0 || blocked) return;

    const targets = [...images];
    const failures: Failure[] = [];
    let removed = 0;

    busy = true;
    summary = null;
    progress = { done: 0, total: targets.length };

    for (const image of targets) {
      try {
        await imageRemove(image.id, force);
        removed += 1;
      } catch (caught) {
        failures.push({ image, error: normalizeError(caught) });
      }
      progress = { done: removed + failures.length, total: targets.length };
    }

    busy = false;
    progress = null;
    summary = { removed, failures };

    const failed = failures.length;
    toasts.push({
      kind: failed === 0 ? "success" : removed > 0 ? "warning" : "error",
      title: failed === 0 ? "Imágenes eliminadas" : "Eliminación con errores",
      message:
        failed === 0
          ? `${removed} ${removed === 1 ? "imagen eliminada" : "imágenes eliminadas"}.`
          : `${removed} ${removed === 1 ? "eliminada" : "eliminadas"}, ${failed} con error.`,
    });

    onremoved?.();
    await resources.refresh("images");
  }

  function close(): void {
    open = false;
  }
</script>

<Dialog
  {title}
  bind:open
  {busy}
  {onclose}
  description="Se eliminarán las imágenes seleccionadas del daemon."
>
  <div class="delete">
    {#if summary}
      <p class="delete__status">
        {summary.removed} de {count}
        {count === 1 ? "imagen eliminada" : "imágenes eliminadas"}.
      </p>

      {#if summary.failures.length > 0}
        <ul class="delete__list">
          {#each summary.failures as failure (failure.image.id)}
            <li>
              <span class="mono">{imageReference(failure.image)}</span>
              <span class="delete__error">{failure.error.message}</span>
            </li>
          {/each}
        </ul>
      {/if}
    {:else}
      <p class="delete__warning">Esta acción no se puede deshacer.</p>

      <ul class="delete__list">
        {#each images as image (image.id)}
          <li>
            <span class="delete__ref">
              <span class="mono truncate" title={imageReference(image)}>
                {imageReference(image)}
              </span>
              <span class="delete__id mono">{shortImageId(image.id)}</span>
            </span>
            <span class="delete__usage" class:delete__usage--active={image.containers > 0}>
              {usageLabel(image)}
            </span>
          </li>
        {/each}
      </ul>

      {#if hasUsage}
        <p class="delete__note">
          Alguna imagen está en uso. Forzar la eliminación puede afectar a contenedores que la
          usan.
        </p>
        <Checkbox
          bind:checked={force}
          label="Forzar eliminación"
          description="Elimina aunque un contenedor esté usando la imagen."
          disabled={busy}
        />
      {/if}

      {#if progress}
        <p class="delete__status" role="status">
          Eliminando {progress.done} de {progress.total}...
        </p>
      {/if}
    {/if}
  </div>

  {#snippet actions()}
    {#if summary}
      <Button variant="secondary" onclick={close}>Cerrar</Button>
    {:else}
      <Button variant="secondary" disabled={busy} onclick={close}>Cancelar</Button>
      <Button
        variant="danger"
        loading={busy}
        disabled={count === 0 || blocked}
        title={blocked ? "Marca Forzar eliminación para continuar" : undefined}
        onclick={() => void remove()}
      >
        Eliminar
      </Button>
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

  .delete__warning {
    color: var(--color-danger-ink);
  }

  .delete__note {
    color: var(--color-text-muted);
  }

  .delete__status {
    color: var(--color-text-muted);
  }

  .delete__list {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-height: calc(var(--layout-row-height) * 6);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
    list-style: none;
  }

  .delete__list li {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .delete__ref {
    display: flex;
    align-items: baseline;
    gap: var(--space-2);
    min-width: 0;
  }

  .delete__id {
    flex: none;
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .delete__usage {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    word-break: break-word;
  }

  .delete__usage--active {
    color: var(--color-warning-ink);
  }

  .delete__error {
    color: var(--color-danger-ink);
    font-size: var(--text-xs);
  }
</style>

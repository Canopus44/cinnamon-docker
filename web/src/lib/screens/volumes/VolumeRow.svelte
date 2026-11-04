<script lang="ts">
  import { Copy, Eye, Trash2 } from "lucide-svelte";
  import type { VolumeDto } from "../../api/types";
  import Badge from "../../components/Badge.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import Menu from "../../components/Menu.svelte";
  import MenuItem from "../../components/MenuItem.svelte";
  import { router } from "../../router/router.svelte";
  import { formatBytes } from "../../utils/format";
  import { copyText } from "./clipboard";

  type Props = {
    volume: VolumeDto;
    selected: boolean;
    usedBy: string[];
    onselect: (name: string, selected: boolean) => void;
    onopen: (volume: VolumeDto) => void;
    ondelete: (volume: VolumeDto) => void;
    onopenmenu: (event: MouseEvent, volume: VolumeDto) => void;
  };

  let { volume, selected, usedBy, onselect, onopen, ondelete, onopenmenu }: Props = $props();

  const href = $derived(router.hashFor({ section: "volumes", id: volume.name, tab: null }));

  const sizeLabel = $derived(volume.size === null ? "-" : formatBytes(volume.size));
  const sizeTitle = $derived(
    volume.size === null ? "Docker no informa el tamaño" : sizeLabel,
  );

  const usageTitle = $derived.by(() => {
    if (usedBy.length > 0) return `En uso por: ${usedBy.join(", ")}`;
    if (volume.refCount === null) return "Docker no informa el uso";
    if (volume.refCount === 0) return "Sin uso";
    return "En uso";
  });
</script>

<!-- El enlace del nombre se estira sobre la fila: el clic en cualquier hueco abre el detalle. -->
<div
  class="row"
  role="row"
  tabindex="-1"
  class:row--selected={selected}
  oncontextmenu={(event) => onopenmenu(event, volume)}
>
  <span class="cell cell--select">
    <input
      class="row__checkbox"
      type="checkbox"
      aria-label={`Seleccionar ${volume.name}`}
      checked={selected}
      onchange={(event) => onselect(volume.name, event.currentTarget.checked)}
    />
  </span>

  <span class="cell cell--name">
    <a class="row__name truncate" {href} title={volume.name}>{volume.name}</a>
  </span>

  <span class="cell cell--driver truncate" title={volume.driver}>{volume.driver}</span>

  <span class="cell cell--size num" title={sizeTitle}>{sizeLabel}</span>

  <span class="cell cell--usage" title={usageTitle}>
    {#if volume.refCount !== null && volume.refCount > 0}
      <Badge variant="info">{volume.refCount}</Badge>
    {:else}
      <span class="row__muted">-</span>
    {/if}
  </span>

  <span class="cell cell--mount">
    <button
      type="button"
      class="row__mount mono truncate"
      title={volume.mountpoint ? `Copiar ${volume.mountpoint}` : "Sin punto de montaje"}
      disabled={!volume.mountpoint}
      onclick={() => void copyText(volume.mountpoint, "Punto de montaje copiado")}
    >
      {volume.mountpoint || "Sin datos"}
    </button>
  </span>

  <span class="cell cell--actions">
    <span class="row__actions">
      <IconButton label="Ver detalle" title="Ver detalle" onclick={() => onopen(volume)}>
        <Eye class="icon icon--sm" aria-hidden="true" />
      </IconButton>
      <IconButton label="Eliminar volumen" title="Eliminar" onclick={() => ondelete(volume)}>
        <Trash2 class="icon icon--sm" aria-hidden="true" />
      </IconButton>

      <Menu label={`Acciones de ${volume.name}`} align="end">
        <MenuItem onclick={() => void copyText(volume.name, "Nombre copiado")}>
          {#snippet icon()}
            <Copy class="icon icon--sm" />
          {/snippet}
          Copiar nombre
        </MenuItem>
        <MenuItem
          disabled={!volume.mountpoint}
          onclick={() => void copyText(volume.mountpoint, "Punto de montaje copiado")}
        >
          {#snippet icon()}
            <Copy class="icon icon--sm" />
          {/snippet}
          Copiar punto de montaje
        </MenuItem>
        <MenuItem separator />
        <MenuItem destructive onclick={() => ondelete(volume)}>
          {#snippet icon()}
            <Trash2 class="icon icon--sm" />
          {/snippet}
          Eliminar
        </MenuItem>
      </Menu>
    </span>
  </span>
</div>

<style>
  .row {
    position: relative;
    display: grid;
    grid-template-columns: var(--vol-columns);
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    height: 100%;
    min-width: 0;
    border-radius: var(--radius-sm);
  }

  .row--selected {
    background: var(--color-selected-bg);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-selected-border);
  }

  .cell {
    min-width: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .cell--select {
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .row__checkbox {
    width: var(--icon-size-md);
    height: var(--icon-size-md);
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .cell--name {
    display: flex;
  }

  .row__name {
    color: var(--color-text);
    font-weight: var(--weight-medium);
  }

  /* Enlace estirado: el ::after del nombre cubre la fila entera. */
  .row__name::after {
    content: "";
    position: absolute;
    inset: 0;
  }

  .row__name:hover {
    text-decoration: underline;
  }

  /* Por encima del enlace estirado, para que no se coman los clics. */
  .cell--select,
  .cell--mount,
  .cell--actions {
    position: relative;
    z-index: 1;
  }

  .cell--size {
    text-align: right;
  }

  .row__muted {
    color: var(--color-text-subtle);
  }

  .cell--mount {
    display: flex;
  }

  .row__mount {
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text-subtle);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    text-align: left;
    cursor: pointer;
  }

  .row__mount:hover:not(:disabled) {
    color: var(--color-text);
    text-decoration: underline;
  }

  .row__mount:disabled {
    cursor: default;
    pointer-events: none;
  }

  .cell--actions {
    display: flex;
    justify-content: flex-end;
  }

  .row__actions {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    opacity: 0;
    transition: opacity var(--duration-fast) var(--ease-standard);
  }

  .row:hover .row__actions,
  .row:focus-within .row__actions {
    opacity: 1;
  }

  /* Cortes alineados con --vol-columns en VolumesScreen. */
  @media (max-width: 1100px) {
    .cell--mount {
      display: none;
    }
  }

  @media (max-width: 880px) {
    .cell--driver {
      display: none;
    }
  }
</style>

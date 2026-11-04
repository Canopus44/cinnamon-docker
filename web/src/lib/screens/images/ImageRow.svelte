<script lang="ts">
  import { Copy, Eye, History, Play, Trash2 } from "lucide-svelte";
  import type { ImageDto } from "../../api/types";
  import Badge from "../../components/Badge.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import Menu from "../../components/Menu.svelte";
  import MenuItem from "../../components/MenuItem.svelte";
  import {
    formatImageCreated,
    formatImageSize,
    imageReference,
    imageTags,
    shortImageId,
  } from "./format";

  type Props = {
    image: ImageDto;
    selected: boolean;
    onselect: () => void;
    onopen: (image: ImageDto) => void;
    oninspect: (image: ImageDto) => void;
    onhistory: (image: ImageDto) => void;
    onrun: (image: ImageDto) => void;
    oncopy: (image: ImageDto) => void;
    ondelete: (image: ImageDto) => void;
    onopenmenu: (image: ImageDto, x: number, y: number) => void;
  };

  let {
    image,
    selected,
    onselect,
    onopen,
    oninspect,
    onhistory,
    onrun,
    oncopy,
    ondelete,
    onopenmenu,
  }: Props = $props();

  let rowEl = $state<HTMLDivElement | null>(null);

  const reference = $derived(imageReference(image));
  const untagged = $derived(imageTags(image).length === 0);
  const shortId = $derived(shortImageId(image.id));
  const size = $derived(formatImageSize(image.size));
  const created = $derived(formatImageCreated(image.created));
  const usageTitle = $derived.by(() => {
    if (image.usedBy.length > 0) return `En uso por: ${image.usedBy.join(", ")}`;
    if (image.containers > 0) return "En uso por contenedores";
    return "Sin uso";
  });

  function isActionTarget(target: EventTarget | null): boolean {
    return (
      target instanceof Element &&
      target.closest("button, input, label, a, [role='menu'], [role='menuitem']") !== null
    );
  }

  function open(event: MouseEvent): void {
    if (isActionTarget(event.target)) return;
    onopen(image);
  }

  function openContext(x: number, y: number): void {
    onopenmenu(image, x, y);
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === "Enter") {
      event.preventDefault();
      onopen(image);
      return;
    }

    if (event.key === " ") {
      event.preventDefault();
      onselect();
      return;
    }

    if (event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey)) {
      event.preventDefault();
      const rect = rowEl?.getBoundingClientRect();
      if (rect) openContext(rect.left + 24, rect.top + rect.height);
    }
  }
</script>

<div
  class="row"
  class:row--selected={selected}
  role="row"
  aria-selected={selected ? "true" : "false"}
  tabindex="0"
  bind:this={rowEl}
  onclick={open}
  onkeydown={onKeydown}
  oncontextmenu={(event) => {
    event.preventDefault();
    openContext(event.clientX, event.clientY);
  }}
>
  <span class="cell cell--select" role="gridcell">
    <input
      class="row__checkbox"
      type="checkbox"
      checked={selected}
      aria-label={`Seleccionar ${reference}`}
      onchange={onselect}
      onclick={(event) => event.stopPropagation()}
    />
  </span>

  <span class="cell cell--name" role="gridcell">
    <span
      class="row__name truncate"
      class:row__name--untagged={untagged}
      title={reference}
    >{reference}</span>
  </span>

  <span class="cell cell--id mono truncate" role="gridcell" title={image.id}>
    {shortId}
  </span>

  <span class="cell cell--size num" role="gridcell" title={size}>{size}</span>

  <span class="cell cell--created" role="gridcell" title={created}>{created}</span>

  <span class="cell cell--usage" role="gridcell" title={usageTitle}>
    {#if image.containers > 0}
      <Badge variant="info">{image.containers}</Badge>
    {:else}
      <span class="row__muted">—</span>
    {/if}
  </span>

  <span class="cell cell--actions" role="gridcell">
    <span class="row__actions">
      <IconButton label="Ejecutar imagen" title="Ejecutar" onclick={() => onrun(image)}>
        <Play class="icon icon--sm" aria-hidden="true" />
      </IconButton>
      <IconButton label="Eliminar imagen" title="Eliminar" onclick={() => ondelete(image)}>
        <Trash2 class="icon icon--sm" aria-hidden="true" />
      </IconButton>

      <Menu label={`Acciones de ${reference}`} align="end">
        <MenuItem onclick={() => oninspect(image)}>
          {#snippet icon()}
            <Eye class="icon icon--sm" />
          {/snippet}
          Inspeccionar
        </MenuItem>
        <MenuItem onclick={() => onhistory(image)}>
          {#snippet icon()}
            <History class="icon icon--sm" />
          {/snippet}
          Historial
        </MenuItem>
        <MenuItem separator />
        <MenuItem onclick={() => oncopy(image)}>
          {#snippet icon()}
            <Copy class="icon icon--sm" />
          {/snippet}
          Copiar ID
        </MenuItem>
        <MenuItem separator />
        <MenuItem destructive onclick={() => ondelete(image)}>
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
    grid-template-columns: var(--images-columns);
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    height: 100%;
    min-width: 0;
    border-radius: var(--radius-sm);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    cursor: pointer;
    outline: none;
  }

  .row--selected {
    background: var(--color-selected-bg);
    box-shadow: inset 0 0 0 var(--border-width) var(--color-selected-border);
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--focus-ring-color);
    outline-offset: calc(var(--focus-ring-offset) * -1);
  }

  .cell {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
  }

  .cell--select {
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: visible;
  }

  .row__checkbox {
    width: var(--icon-size-md);
    height: var(--icon-size-md);
    margin: 0;
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .cell--name {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .row__name {
    color: var(--color-text);
    font-weight: var(--weight-medium);
  }

  .row__name--untagged {
    color: var(--color-text-subtle);
    font-weight: var(--weight-regular);
    font-style: italic;
  }

  .cell--id {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .cell--size {
    text-align: right;
  }

  .row__muted {
    color: var(--color-text-subtle);
  }

  .cell--usage {
    overflow: visible;
  }

  .cell--actions {
    display: flex;
    justify-content: flex-end;
    overflow: visible;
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

  /* Cortes alineados con --images-columns en ImagesScreen. */
  @media (max-width: 1099px) {
    .cell--created {
      display: none;
    }
  }

  @media (max-width: 899px) {
    .cell--id {
      display: none;
    }
  }
</style>

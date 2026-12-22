<script lang="ts">
  import { Eye, Trash2 } from "lucide-svelte";
  import type { NetworkDto } from "../../api/types";
  import IconButton from "../../components/IconButton.svelte";
  import { router } from "../../router/router.svelte";
  import { formatDateTime } from "../../utils/format";

  type Props = {
    network: NetworkDto;
    onopen: (network: NetworkDto) => void;
    ondelete: (network: NetworkDto) => void;
  };

  let { network, onopen, ondelete }: Props = $props();

  const subnetLabel = $derived(
    network.subnets.length > 0 ? network.subnets.join(", ") : "-",
  );
  const createdLabel = $derived(network.created ? formatDateTime(network.created) : "-");

  function isActionTarget(target: EventTarget | null): boolean {
    return (
      target instanceof Element &&
      target.closest("button, a, input, [role='menu'], [role='menuitem']") !== null
    );
  }

  function open(event: MouseEvent): void {
    if (isActionTarget(event.target)) return;
    onopen(network);
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.target !== event.currentTarget) return;
    if (event.key === "Enter") {
      event.preventDefault();
      onopen(network);
    }
  }
</script>

<tr class="row" tabindex="0" onclick={open} onkeydown={onKeydown}>
  <td class="cell cell--name">
    <span class="cell__text truncate" title={network.name}>{network.name}</span>
  </td>
  <td class="cell net-col-driver">
    <span class="cell__text truncate mono" title={network.driver}>{network.driver || "-"}</span>
  </td>
  <td class="cell net-col-scope">
    <span class="cell__text truncate mono" title={network.scope}>{network.scope || "-"}</span>
  </td>
  <td class="cell net-col-subnet">
    <span class="cell__text truncate mono" title={subnetLabel}>{subnetLabel}</span>
  </td>
  <td class="cell net-col-created" title={network.created ?? undefined}>
    <span class="cell__text truncate">{createdLabel}</span>
  </td>
  <td class="cell cell--actions">
    <span class="actions">
      <IconButton label={`Ver detalle de ${network.name}`} title="Ver detalle" onclick={() => onopen(network)}>
        <Eye class="icon icon--sm" aria-hidden="true" />
      </IconButton>
      <IconButton label={`Eliminar red ${network.name}`} title="Eliminar" onclick={() => ondelete(network)}>
        <Trash2 class="icon icon--sm" aria-hidden="true" />
      </IconButton>
    </span>
  </td>
</tr>

<style>
  .row {
    cursor: pointer;
  }

  .row:hover {
    background: var(--color-surface-2);
  }

  .row:focus-visible {
    outline: var(--focus-ring-width) solid var(--focus-ring-color);
    outline-offset: calc(var(--focus-ring-offset) * -1);
  }

  .cell {
    padding: var(--space-2) var(--space-3);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    text-align: left;
    vertical-align: middle;
  }

  .row:last-child .cell {
    border-bottom: 0;
  }

  .cell__text {
    display: block;
  }

  .cell--name {
    max-width: 18rem;
  }

  .cell--name .cell__text {
    color: var(--color-text);
    font-weight: var(--weight-medium);
  }

  .net-col-subnet {
    max-width: 16rem;
  }

  .cell--actions {
    text-align: right;
    white-space: nowrap;
  }

  .actions {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }

  @media (max-width: 980px) {
    .net-col-created {
      display: none;
    }
  }

  @media (max-width: 760px) {
    .net-col-scope {
      display: none;
    }
  }

  @media (max-width: 640px) {
    .net-col-subnet,
    .net-col-driver {
      display: none;
    }
  }
</style>

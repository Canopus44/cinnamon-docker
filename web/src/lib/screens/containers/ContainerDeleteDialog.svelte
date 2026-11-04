<script lang="ts">
  import type { ContainerDto } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { isActiveState } from "../../containers/format";

  type Props = {
    open: boolean;
    targets: ContainerDto[];
    busy: boolean;
    onconfirm: (removeVolumes: boolean) => void;
    onclose: () => void;
  };

  let { open, targets, busy, onconfirm, onclose }: Props = $props();

  let removeVolumes = $state(false);

  const count = $derived(targets.length);
  const running = $derived(targets.filter((target) => isActiveState(target.state)).length);
  const title = $derived(count === 1 ? "Eliminar contenedor" : `Eliminar ${count} contenedores`);
  const summary = $derived(
    count === 1
      ? "El contenedor seleccionado se eliminará del daemon."
      : `Se eliminarán ${count} contenedores del daemon.`,
  );
</script>

<Dialog {title} {open} {busy} {onclose} description={summary}>
  <div class="delete">
    <p class="delete__warning">Esta acción no se puede deshacer.</p>
    {#if running > 0}
      <p class="delete__note">Se detendrán antes de eliminarse.</p>
    {/if}

    <Checkbox
      bind:checked={removeVolumes}
      label="Eliminar también los volúmenes anónimos"
      disabled={busy}
    />
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={onclose}>Cancelar</Button>
    <Button variant="danger" loading={busy} onclick={() => onconfirm(removeVolumes)}>
      Eliminar
    </Button>
  {/snippet}
</Dialog>

<style>
  .delete {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .delete__warning {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
  }

  .delete__note {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }
</style>

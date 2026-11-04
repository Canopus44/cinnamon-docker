<script lang="ts">
  import Button from "../../components/Button.svelte";

  type Props = {
    count: number;
    canStart: boolean;
    canStop: boolean;
    onstart: () => void;
    onstop: () => void;
    onrestart: () => void;
    ondelete: () => void;
    onclear: () => void;
  };

  let { count, canStart, canStop, onstart, onstop, onrestart, ondelete, onclear }: Props =
    $props();

  const summary = $derived(`${count} ${count === 1 ? "seleccionado" : "seleccionados"}`);
</script>

<div class="bulk" role="region" aria-label="Acciones de la selección">
  <span class="bulk__count">{summary}</span>

  <div class="bulk__actions">
    <Button size="sm" variant="secondary" disabled={!canStart} onclick={onstart}>Iniciar</Button>
    <Button size="sm" variant="secondary" disabled={!canStop} onclick={onstop}>Detener</Button>
    <Button size="sm" variant="secondary" disabled={!canStop} onclick={onrestart}>Reiniciar</Button>
    <Button size="sm" variant="danger" onclick={ondelete}>Eliminar</Button>
    <Button size="sm" variant="ghost" onclick={onclear}>Limpiar selección</Button>
  </div>
</div>

<style>
  .bulk {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    flex-wrap: wrap;
    flex: none;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-selected-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
    box-shadow: var(--shadow-2);
  }

  .bulk__count {
    color: var(--color-text);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .bulk__actions {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    flex-wrap: wrap;
  }
</style>

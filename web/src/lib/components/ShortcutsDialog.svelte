<script lang="ts">
  import Dialog from "./Dialog.svelte";

  type Props = {
    open?: boolean;
  };

  let { open = $bindable(false) }: Props = $props();

  const shortcuts = [
    { keys: "Ctrl/Cmd + K", label: "Buscar en la sección activa" },
    { keys: "1", label: "Ir a Contenedores" },
    { keys: "2", label: "Ir a Imágenes" },
    { keys: "3", label: "Ir a Volúmenes" },
    { keys: "4", label: "Ir a Redes" },
    { keys: "Ctrl/Cmd + R", label: "Actualizar los datos" },
    { keys: "?", label: "Ver estos atajos" },
    { keys: "Esc", label: "Cerrar o volver" },
  ];
</script>

<Dialog bind:open title="Atajos de teclado" description="Funcionan con el foco fuera de un campo de texto.">
  <ul class="shortcuts">
    {#each shortcuts as shortcut (shortcut.keys)}
      <li class="shortcuts__item">
        <span class="shortcuts__label">{shortcut.label}</span>
        <kbd class="shortcuts__keys mono">{shortcut.keys}</kbd>
      </li>
    {/each}
  </ul>
</Dialog>

<style>
  .shortcuts {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .shortcuts__item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    min-height: var(--layout-row-height);
    padding: 0 var(--space-1);
    font-size: var(--text-sm);
  }

  .shortcuts__label {
    color: var(--color-text-muted);
  }

  .shortcuts__keys {
    flex: none;
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
    color: var(--color-text);
    font-size: var(--text-xs);
  }
</style>

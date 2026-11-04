<script lang="ts">
  import { Plus, Trash2 } from "lucide-svelte";
  import { normalizeError, volumeCreate } from "../../api/client";
  import type { AppError } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import TextField from "../../components/TextField.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import { shortId } from "../../utils/id";

  type LabelRow = {
    id: string;
    key: string;
    value: string;
  };

  type Props = {
    open?: boolean;
    oncreated?: () => void;
  };

  let { open = $bindable(false), oncreated }: Props = $props();

  let name = $state("");
  let driver = $state("local");
  let rows = $state<LabelRow[]>([]);
  let nameError = $state("");
  let labelErrors = $state<Record<string, string>>({});
  let formError = $state<AppError | null>(null);
  let busy = $state(false);

  $effect(() => {
    if (!open) return;
    name = "";
    driver = "local";
    rows = [];
    nameError = "";
    labelErrors = {};
    formError = null;
    busy = false;
  });

  function addRow(): void {
    rows = [...rows, { id: shortId(6), key: "", value: "" }];
  }

  function removeRow(id: string): void {
    rows = rows.filter((row) => row.id !== id);
  }

  function collectLabels(): Record<string, string> | null {
    const labels: Record<string, string> = {};
    const errors: Record<string, string> = {};

    for (const row of rows) {
      const key = row.key.trim();
      const value = row.value.trim();
      if (!key) {
        if (value) errors[row.id] = "La clave no puede estar vacía";
        continue;
      }
      if (key in labels) {
        errors[row.id] = "Etiqueta duplicada";
        continue;
      }
      labels[key] = value;
    }

    labelErrors = errors;
    return Object.keys(errors).length > 0 ? null : labels;
  }

  async function submit(): Promise<void> {
    if (busy) return;

    const cleanName = name.trim();
    nameError = /\s/.test(cleanName) ? "El nombre no puede tener espacios" : "";
    const labels = collectLabels();
    if (nameError || !labels) return;

    busy = true;
    formError = null;

    try {
      const created = await volumeCreate(cleanName || null, driver.trim() || null, labels);
      toasts.push({ kind: "success", title: "Volumen creado", message: created.name });
      open = false;
      oncreated?.();
    } catch (caught) {
      formError = normalizeError(caught);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  bind:open
  title="Crear volumen"
  description="Docker asigna un nombre si dejas el campo vacío."
  {busy}
>
  <div class="form">
    <TextField
      label="Nombre"
      bind:value={name}
      placeholder="opcional"
      hint="Sin espacios. Si lo dejas vacío, Docker genera uno."
      error={nameError}
      disabled={busy}
    />

    <TextField
      label="Driver"
      bind:value={driver}
      placeholder="local"
      hint="Driver de Docker. Por defecto, local."
      disabled={busy}
    />

    <fieldset class="labels">
      <legend class="labels__legend">Etiquetas</legend>

      {#each rows as row (row.id)}
        <div class="labels__row">
          <TextField
            label="Clave"
            bind:value={row.key}
            placeholder="clave"
            error={labelErrors[row.id]}
            disabled={busy}
          />
          <TextField label="Valor" bind:value={row.value} placeholder="valor" disabled={busy} />
          <span class="labels__remove">
            <IconButton
              label="Quitar etiqueta"
              title="Quitar etiqueta"
              disabled={busy}
              onclick={() => removeRow(row.id)}
            >
              <Trash2 class="icon icon--sm" aria-hidden="true" />
            </IconButton>
          </span>
        </div>
      {/each}

      <div>
        <Button size="sm" variant="secondary" disabled={busy} onclick={addRow}>
          {#snippet icon()}
            <Plus class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Añadir etiqueta
        </Button>
      </div>

      <p class="labels__hint">Puedes dejar el valor vacío.</p>
    </fieldset>

    {#if formError}
      <p class="form__error" role="alert">{formError.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>Cancelar</Button>
    <Button variant="primary" loading={busy} onclick={() => void submit()}>Crear volumen</Button>
  {/snippet}
</Dialog>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .form__error {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .labels {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .labels__legend {
    padding: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .labels__row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--control-gap);
    min-width: 0;
  }

  .labels__remove {
    margin-top: calc(var(--text-sm) * var(--leading-sm) + var(--field-gap));
  }

  .labels__hint {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }
</style>

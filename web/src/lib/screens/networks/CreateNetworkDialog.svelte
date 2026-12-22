<script lang="ts">
  import { normalizeError, networkCreate } from "../../api/client";
  import type { AppError } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import Select from "../../components/Select.svelte";
  import Switch from "../../components/Switch.svelte";
  import TextField from "../../components/TextField.svelte";
  import { resources } from "../../stores/resources.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import KeyValueEditor, { type KeyValueEntry } from "../images/KeyValueEditor.svelte";

  type Props = {
    open?: boolean;
    oncreated?: () => void;
  };

  let { open = $bindable(false), oncreated }: Props = $props();

  const driverOptions = [
    { value: "bridge", label: "bridge" },
    { value: "overlay", label: "overlay" },
  ];

  let name = $state("");
  let driver = $state("bridge");
  let internal = $state(false);
  let attachable = $state(false);
  let labels = $state<KeyValueEntry[]>([]);
  let nameError = $state("");
  let labelErrors = $state<(string | undefined)[]>([]);
  let formError = $state<AppError | null>(null);
  let busy = $state(false);

  $effect(() => {
    if (!open) return;
    name = "";
    driver = "bridge";
    internal = false;
    attachable = false;
    labels = [];
    nameError = "";
    labelErrors = [];
    formError = null;
    busy = false;
  });

  function collectLabels(): Record<string, string> | null {
    const result: Record<string, string> = {};
    const errors: (string | undefined)[] = [];
    let hasErrors = false;

    labels.forEach((entry, index) => {
      const key = entry.key.trim();
      const value = entry.value.trim();
      if (!key) {
        if (value) {
          errors[index] = "La clave no puede estar vacía";
          hasErrors = true;
        }
        return;
      }
      if (key in result) {
        errors[index] = "Etiqueta duplicada";
        hasErrors = true;
        return;
      }
      result[key] = value;
    });

    labelErrors = errors;
    return hasErrors ? null : result;
  }

  async function submit(): Promise<void> {
    if (busy) return;

    const cleanName = name.trim();
    if (cleanName.length === 0) {
      nameError = "El nombre es obligatorio";
    } else if (/\s/.test(cleanName)) {
      nameError = "El nombre no puede tener espacios";
    } else {
      nameError = "";
    }

    const labelMap = collectLabels();
    if (nameError || !labelMap) return;

    busy = true;
    formError = null;

    try {
      const created = await networkCreate({
        name: cleanName,
        driver,
        internal,
        attachable,
        labels: labelMap,
      });

      toasts.push(
        created.warning
          ? {
              kind: "warning",
              title: "Red creada con avisos",
              message: `${cleanName}. ${created.warning}`,
            }
          : { kind: "success", title: "Red creada", message: cleanName },
      );

      open = false;
      await resources.refresh("networks");
      oncreated?.();
    } catch (caught) {
      const error = normalizeError(caught);
      formError = error;
      toasts.push({
        kind: "error",
        title: "No se pudo crear la red",
        message: error.action ?? error.message,
      });
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  bind:open
  title="Crear red"
  description="La red se crea en el daemon de Docker."
  {busy}
>
  <div class="form">
    <div class="form__field">
      <TextField
        label="Nombre"
        bind:value={name}
        placeholder="mi-red"
        hint="Obligatorio. Debe ser único en el daemon."
        required
        disabled={busy}
      />
      {#if nameError}
        <p class="form__error" role="alert">{nameError}</p>
      {/if}
    </div>

    <Select
      label="Driver"
      options={driverOptions}
      bind:value={driver}
      hint="Por defecto, bridge."
      disabled={busy}
    />

    <div class="form__switches">
      <Switch
        bind:checked={internal}
        label="Internal"
        description="Sin acceso a redes externas."
        disabled={busy}
      />
      <Switch
        bind:checked={attachable}
        label="Attachable"
        description="Permite conectar contenedores manualmente."
        disabled={busy}
      />
    </div>

    <KeyValueEditor
      bind:entries={labels}
      legend="Etiquetas"
      keyLabel="Clave"
      valueLabel="Valor"
      keyPlaceholder="clave"
      valuePlaceholder="valor"
      addLabel="Añadir etiqueta"
      removeLabel="Quitar etiqueta"
      hint="Puedes dejar el valor vacío."
      errors={labelErrors}
      disabled={busy}
    />

    {#if labelErrors.some((message) => Boolean(message))}
      <p class="form__error" role="alert">Revisa las etiquetas marcadas.</p>
    {/if}

    {#if formError}
      <p class="form__error" role="alert">{formError.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>Cancelar</Button>
    <Button variant="primary" loading={busy} onclick={() => void submit()}>Crear red</Button>
  {/snippet}
</Dialog>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .form__field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .form__switches {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .form__error {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }
</style>

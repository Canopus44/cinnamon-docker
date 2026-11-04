<script lang="ts">
  import { Play, Plus, Trash2 } from "lucide-svelte";
  import { containerCreate, normalizeError } from "../../api/client";
  import type {
    AppError,
    CreateContainerSpec,
    PortSpec,
    VolumeMountSpec,
  } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import Select from "../../components/Select.svelte";
  import TextField from "../../components/TextField.svelte";
  import { shortId } from "../../utils/id";
  import KeyValueEditor, { type KeyValueEntry } from "./KeyValueEditor.svelte";

  type PortRow = {
    id: string;
    host: string;
    container: string;
    protocol: string;
  };

  type VolumeRow = {
    id: string;
    source: string;
    target: string;
    readOnly: boolean;
  };

  type PortErrors = {
    host?: string;
    container?: string;
  };

  type VolumeErrors = {
    source?: string;
    target?: string;
  };

  type Props = {
    open?: boolean;
    image: string;
    onclose?: () => void;
    oncreated?: (containerId: string) => void;
  };

  let { open = $bindable(false), image, onclose, oncreated }: Props = $props();

  const protocolOptions = [
    { value: "tcp", label: "TCP" },
    { value: "udp", label: "UDP" },
  ];

  let name = $state("");
  let ports = $state<PortRow[]>([]);
  let env = $state<KeyValueEntry[]>([]);
  let volumes = $state<VolumeRow[]>([]);
  let command = $state("");
  let autoStart = $state(true);

  let nameError = $state("");
  let portErrors = $state<Record<string, PortErrors>>({});
  let envErrors = $state<(string | undefined)[]>([]);
  let volumeErrors = $state<Record<string, VolumeErrors>>({});
  let formError = $state<AppError | null>(null);
  let busy = $state(false);

  const envKeyPattern = /^[A-Za-z_][A-Za-z0-9_]*$/;

  function addPort(): void {
    ports = [...ports, { id: shortId(6), host: "", container: "", protocol: "tcp" }];
  }

  function removePort(id: string): void {
    ports = ports.filter((row) => row.id !== id);
  }

  function addVolume(): void {
    volumes = [...volumes, { id: shortId(6), source: "", target: "", readOnly: false }];
  }

  function removeVolume(id: string): void {
    volumes = volumes.filter((row) => row.id !== id);
  }

  function portValue(value: string): number | null {
    const text = value.trim();
    if (!/^\d+$/.test(text)) return null;
    const port = Number(text);
    return port >= 1 && port <= 65535 ? port : null;
  }

  function portMessage(value: string): string {
    const text = value.trim();
    if (!text) return "Indica un puerto";
    if (!/^\d+$/.test(text)) return "Solo números";
    return "Debe estar entre 1 y 65535";
  }

  function validatePorts(): PortSpec[] | null {
    const errors: Record<string, PortErrors> = {};
    const specs: PortSpec[] = [];

    for (const row of ports) {
      const host = portValue(row.host);
      const container = portValue(row.container);
      if (host === null || container === null) {
        errors[row.id] = {
          host: host === null ? portMessage(row.host) : undefined,
          container: container === null ? portMessage(row.container) : undefined,
        };
        continue;
      }
      specs.push({ host, container, protocol: row.protocol });
    }

    portErrors = errors;
    return Object.keys(errors).length > 0 ? null : specs;
  }

  function validateEnv(): string[] | null {
    const errors: (string | undefined)[] = [];
    const values: string[] = [];
    const seen = new Set<string>();

    env.forEach((entry, index) => {
      const key = entry.key.trim();
      const value = entry.value;
      if (!key && !value) return;

      if (!key) {
        errors[index] = "La clave es obligatoria";
        return;
      }
      if (!envKeyPattern.test(key)) {
        errors[index] = "Clave no válida";
        return;
      }
      if (seen.has(key)) {
        errors[index] = "Variable duplicada";
        return;
      }

      seen.add(key);
      values.push(`${key}=${value}`);
    });

    envErrors = errors;
    return errors.some(Boolean) ? null : values;
  }

  function validateVolumes(): VolumeMountSpec[] | null {
    const errors: Record<string, VolumeErrors> = {};
    const specs: VolumeMountSpec[] = [];

    for (const row of volumes) {
      const source = row.source.trim();
      const target = row.target.trim();
      if (!source || !target) {
        errors[row.id] = {
          source: source ? undefined : "Indica el origen",
          target: target ? undefined : "Indica el destino",
        };
        continue;
      }
      specs.push({ source, target, readOnly: row.readOnly });
    }

    volumeErrors = errors;
    return Object.keys(errors).length > 0 ? null : specs;
  }

  async function submit(): Promise<void> {
    if (busy) return;

    const cleanName = name.trim();
    nameError = /\s/.test(cleanName) ? "El nombre no puede tener espacios" : "";

    const portSpecs = validatePorts();
    const envValues = validateEnv();
    const volumeSpecs = validateVolumes();
    if (nameError || !portSpecs || !envValues || !volumeSpecs) return;

    const spec: CreateContainerSpec = {
      image: image.trim(),
      name: cleanName || null,
      ports: portSpecs,
      env: envValues,
      volumes: volumeSpecs,
      command: command.trim() || null,
      autoStart,
    };

    busy = true;
    formError = null;

    try {
      const created = await containerCreate(spec);
      open = false;
      oncreated?.(created.id);
    } catch (caught) {
      formError = normalizeError(caught);
    } finally {
      busy = false;
    }
  }

  $effect(() => {
    if (!open) return;
    name = "";
    ports = [];
    env = [];
    volumes = [];
    command = "";
    autoStart = true;
    nameError = "";
    portErrors = {};
    envErrors = [];
    volumeErrors = {};
    formError = null;
    busy = false;
  });
</script>

<Dialog
  bind:open
  title="Ejecutar imagen"
  description="Crea un contenedor a partir de esta imagen."
  {busy}
  {onclose}
>
  <div class="run">
    <TextField
      label="Imagen"
      value={image}
      hint="La imagen no se puede cambiar desde este diálogo."
      disabled
      mono
    />

    <TextField
      label="Nombre"
      bind:value={name}
      placeholder="opcional"
      hint="Si lo dejas vacío, Docker genera un nombre."
      error={nameError}
      disabled={busy}
    />

    <fieldset class="section">
      <legend class="section__legend">Puertos</legend>

      {#each ports as row, index (row.id)}
        <div class="section__row section__row--port">
          <TextField
            label="Host"
            ariaLabel={`Puerto host ${index + 1}`}
            bind:value={row.host}
            placeholder="8080"
            error={portErrors[row.id]?.host}
            mono
            disabled={busy}
          />
          <TextField
            label="Contenedor"
            ariaLabel={`Puerto contenedor ${index + 1}`}
            bind:value={row.container}
            placeholder="80"
            error={portErrors[row.id]?.container}
            mono
            disabled={busy}
          />
          <Select
            label="Protocolo"
            bind:value={row.protocol}
            options={protocolOptions}
            disabled={busy}
          />
          <span class="section__remove">
            <IconButton
              label="Quitar puerto"
              title="Quitar puerto"
              disabled={busy}
              onclick={() => removePort(row.id)}
            >
              <Trash2 class="icon icon--sm" aria-hidden="true" />
            </IconButton>
          </span>
        </div>
      {/each}

      <div>
        <Button size="sm" variant="secondary" disabled={busy} onclick={addPort}>
          {#snippet icon()}
            <Plus class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Añadir puerto
        </Button>
      </div>
    </fieldset>

    <KeyValueEditor
      bind:entries={env}
      legend="Variables de entorno"
      keyLabel="Variable"
      valueLabel="Valor"
      keyPlaceholder="NOMBRE"
      valuePlaceholder="valor"
      addLabel="Añadir variable"
      removeLabel="Quitar variable"
      hint="Formato NOMBRE=valor. La clave admite letras, números y guion bajo."
      errors={envErrors}
      disabled={busy}
    />

    <fieldset class="section">
      <legend class="section__legend">Volúmenes</legend>

      {#each volumes as row, index (row.id)}
        <div class="section__row section__row--volume">
          <TextField
            label="Origen"
            ariaLabel={`Origen del volumen ${index + 1}`}
            bind:value={row.source}
            placeholder="/ruta/host o volumen"
            error={volumeErrors[row.id]?.source}
            mono
            disabled={busy}
          />
          <TextField
            label="Destino"
            ariaLabel={`Destino del volumen ${index + 1}`}
            bind:value={row.target}
            placeholder="/ruta/contenedor"
            error={volumeErrors[row.id]?.target}
            mono
            disabled={busy}
          />
          <div class="section__check">
            <Checkbox label="Solo lectura" bind:checked={row.readOnly} disabled={busy} />
          </div>
          <span class="section__remove">
            <IconButton
              label="Quitar volumen"
              title="Quitar volumen"
              disabled={busy}
              onclick={() => removeVolume(row.id)}
            >
              <Trash2 class="icon icon--sm" aria-hidden="true" />
            </IconButton>
          </span>
        </div>
      {/each}

      <div>
        <Button size="sm" variant="secondary" disabled={busy} onclick={addVolume}>
          {#snippet icon()}
            <Plus class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Añadir volumen
        </Button>
      </div>
    </fieldset>

    <TextField
      label="Comando"
      bind:value={command}
      placeholder="opcional"
      hint="Se pasa como argumentos al contenedor. Admite comillas para agrupar."
      disabled={busy}
      mono
    />

    <Checkbox
      label="Iniciar al crear"
      description="Arranca el contenedor en cuanto se cree."
      bind:checked={autoStart}
      disabled={busy}
    />

    {#if formError}
      <p class="run__error" role="alert">{formError.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>Cancelar</Button>
    <Button variant="primary" loading={busy} onclick={() => void submit()}>
      {#snippet icon()}
        <Play class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      Crear contenedor
    </Button>
  {/snippet}
</Dialog>

<style>
  .run {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .run__error {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .section__legend {
    padding: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .section__row {
    display: grid;
    align-items: start;
    gap: var(--control-gap);
    min-width: 0;
  }

  .section__row--port {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) minmax(0, 7rem) auto;
  }

  .section__row--volume {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  }

  .section__check,
  .section__remove {
    margin-top: calc(var(--text-sm) * var(--leading-sm) + var(--field-gap));
  }

  .section__row--volume .section__remove {
    justify-self: end;
  }
</style>

<script lang="ts">
  import { Download, RotateCw } from "lucide-svelte";
  import { normalizeError } from "../../api/client";
  import { imagePull, imagePullCancel } from "../../api/streams";
  import type { PullEvent } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import ProgressBar from "../../components/ProgressBar.svelte";
  import TextField from "../../components/TextField.svelte";
  import { formatBytes } from "../../utils/format";

  type PullLayer = {
    id: string;
    status: string;
    current: number | null;
    total: number | null;
  };

  type Phase = "form" | "pulling" | "error";

  type Props = {
    open?: boolean;
    initialReference?: string;
    onclose?: () => void;
    onpulled?: (reference: string) => void;
  };

  let { open = $bindable(false), initialReference = "", onclose, onpulled }: Props = $props();

  let reference = $state("");
  let referenceError = $state("");
  let phase = $state<Phase>("form");
  let statusLine = $state("");
  let layers = $state<PullLayer[]>([]);
  let errorMessage = $state("");
  let authRequired = $state(false);

  let sessionId: string | null = null;
  let runToken = 0;

  const totals = $derived.by(() => {
    let current = 0;
    let total = 0;
    for (const layer of layers) {
      if (layer.total === null || layer.total <= 0) continue;
      total += layer.total;
      current += Math.min(layer.current ?? 0, layer.total);
    }
    return { current, total };
  });

  const determinate = $derived(totals.total > 0);
  const currentStatus = $derived(statusLine || "Preparando la descarga...");

  function looksLikeAuthError(message: string): boolean {
    return /401|unauthorized|authentication required|docker login|autenticaci/i.test(message);
  }

  function fail(message: string): void {
    sessionId = null;
    errorMessage = message;
    authRequired = looksLikeAuthError(message);
    phase = "error";
  }

  function upsertLayer(event: PullEvent): void {
    const id = event.id;
    if (!id) return;

    const existing = layers.find((layer) => layer.id === id);
    const next: PullLayer = {
      id,
      status: event.status || existing?.status || "",
      current: event.current ?? existing?.current ?? null,
      total: event.total ?? existing?.total ?? null,
    };

    layers = existing
      ? layers.map((layer) => (layer.id === id ? next : layer))
      : [...layers, next];
  }

  function handleEvent(event: PullEvent, token: number): void {
    if (token !== runToken) return;

    if (event.kind === "done") {
      sessionId = null;
      open = false;
      onpulled?.(reference.trim());
      return;
    }

    if (event.kind === "error") {
      fail(event.message ?? "No se pudo descargar la imagen");
      return;
    }

    if (event.id) {
      upsertLayer(event);
    } else if (event.status) {
      statusLine = event.status;
    }
  }

  async function start(): Promise<void> {
    const cleanReference = reference.trim();
    if (!cleanReference) {
      referenceError = "Escribe la referencia de la imagen";
      return;
    }

    referenceError = "";
    errorMessage = "";
    authRequired = false;
    statusLine = "";
    layers = [];
    const token = ++runToken;
    phase = "pulling";

    try {
      sessionId = await imagePull(cleanReference, (event) => handleEvent(event, token));
    } catch (caught) {
      if (token !== runToken) return;
      fail(normalizeError(caught).message);
    }
  }

  function cancel(): void {
    runToken += 1;
    const session = sessionId;
    sessionId = null;
    open = false;
    if (session) void imagePullCancel(session).catch(() => undefined);
  }

  $effect(() => {
    if (!open) return;
    reference = initialReference;
    referenceError = "";
    phase = "form";
    statusLine = "";
    layers = [];
    errorMessage = "";
    authRequired = false;
    sessionId = null;
    runToken += 1;
  });
</script>

<Dialog
  bind:open
  title="Descargar imagen"
  description="Docker descarga la imagen desde su registro."
  busy={phase === "pulling"}
  {onclose}
>
  <div class="pull">
    {#if phase === "form"}
      <TextField
        label="Referencia"
        bind:value={reference}
        placeholder="nginx:latest"
        hint="Acepta nombres simples y completos, por ejemplo ghcr.io/org/imagen:tag."
        error={referenceError}
        required
        mono
        oninput={() => (referenceError = "")}
      />
    {:else if phase === "pulling"}
      <div class="pull__status">
        <span class="pull__label">Estado actual</span>
        <span class="pull__value">{currentStatus}</span>
      </div>

      <ProgressBar
        label="Progreso de la descarga"
        value={determinate ? totals.current : undefined}
        max={determinate ? totals.total : 100}
      />

      {#if determinate}
        <p class="pull__bytes num">
          {formatBytes(totals.current)} de {formatBytes(totals.total)}
        </p>
      {/if}

      {#if layers.length > 0}
        <ul class="pull__layers">
          {#each layers as layer (layer.id)}
            <li class="pull__layer">
              <span class="mono pull__layer-id">{layer.id.replace(/^sha256:/, "").slice(0, 12)}</span>
              <span class="pull__layer-status">{layer.status || "En espera"}</span>
              {#if layer.total !== null && layer.total > 0}
                <span class="pull__layer-bytes num">
                  {formatBytes(Math.min(layer.current ?? 0, layer.total))} de
                  {formatBytes(layer.total)}
                </span>
              {/if}
            </li>
          {/each}
        </ul>
      {/if}
    {:else}
      <div class="pull__error" role="alert">
        <p class="pull__error-message">{errorMessage}</p>
        {#if authRequired}
          <p class="pull__error-hint">
            Registro privado: ejecuta docker login en el equipo y vuelve a intentarlo. La descarga
            no se reintenta automáticamente.
          </p>
        {/if}
      </div>
    {/if}
  </div>

  {#snippet actions()}
    {#if phase === "pulling"}
      <Button variant="secondary" onclick={cancel}>Cancelar descarga</Button>
    {:else if phase === "error"}
      <Button variant="secondary" onclick={() => (open = false)}>Cerrar</Button>
      <Button variant="primary" onclick={() => void start()}>
        {#snippet icon()}
          <RotateCw class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Reintentar
      </Button>
    {:else}
      <Button variant="secondary" onclick={() => (open = false)}>Cancelar</Button>
      <Button variant="primary" onclick={() => void start()}>
        {#snippet icon()}
          <Download class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Descargar
      </Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .pull {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .pull__status {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .pull__label {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .pull__value {
    color: var(--color-text);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .pull__bytes {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .pull__layers {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-height: calc(var(--layout-row-height) * 6);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    overflow: auto;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-surface-2);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
    list-style: none;
  }

  .pull__layer {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: var(--space-2);
    align-items: baseline;
  }

  .pull__layer-id {
    color: var(--color-text-subtle);
  }

  .pull__layer-status {
    min-width: 0;
    overflow: hidden;
    color: var(--color-text);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pull__layer-bytes {
    color: var(--color-text-subtle);
  }

  .pull__error {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
  }

  .pull__error-message {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .pull__error-hint {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }
</style>

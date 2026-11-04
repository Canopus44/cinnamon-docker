<script lang="ts">
  import { CirclePlay, CircleStop, Copy } from "lucide-svelte";
  import { engineStart, engineStop, normalizeError } from "../../api/client";
  import type { AppError } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import ConfirmDialog from "../../components/ConfirmDialog.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import { daemon } from "../../stores/daemon.svelte";
  import { resources } from "../../stores/resources.svelte";
  import { toasts } from "../../stores/toasts.svelte";
  import { copyText } from "./clipboard";

  let busy = $state(false);
  let error = $state<AppError | null>(null);
  let stopOpen = $state(false);

  const running = $derived(daemon.isRunning);

  async function run(op: "start" | "stop"): Promise<void> {
    busy = true;
    error = null;
    try {
      const status = op === "start" ? await engineStart() : await engineStop();
      daemon.apply(status);
      await resources.loadAll();
      const message =
        status.state === "running"
          ? `Docker ${status.version ?? "en ejecución"}`.trim()
          : op === "start"
            ? "El motor todavía no responde; se reintentará automáticamente"
            : "Docker no está en ejecución";
      toasts.push({
        kind: "success",
        title: op === "start" ? "Motor iniciado" : "Motor detenido",
        message,
      });
    } catch (caught) {
      const normalized = normalizeError(caught);
      error = normalized;
      toasts.push({
        kind: "error",
        title: op === "start" ? "No se pudo iniciar el motor" : "No se pudo detener el motor",
        message: normalized.message,
      });
    } finally {
      busy = false;
      stopOpen = false;
    }
  }

  async function copyAction(): Promise<void> {
    if (!error?.action) return;
    const copied = await copyText(error.action);
    toasts.push(
      copied
        ? { kind: "success", title: "Comando copiado" }
        : { kind: "error", title: "No se pudo copiar el comando" },
    );
  }
</script>

<div class="engine">
  <p class="engine__hint">
    {#if running}
      Detener el motor apaga todos los contenedores de todos los proyectos.
    {:else}
      Iniciar el motor pide autenticación de administrador con pkexec o systemctl.
    {/if}
  </p>

  <div class="engine__actions">
    {#if running}
      <Button variant="danger" disabled={busy} onclick={() => (stopOpen = true)}>
        {#snippet icon()}
          <CircleStop class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Detener motor
      </Button>
    {:else}
      <Button variant="primary" loading={busy} onclick={() => void run("start")}>
        {#snippet icon()}
          <CirclePlay class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Iniciar motor
      </Button>
    {/if}
  </div>

  {#if error}
    <div class="engine__error" role="alert">
      <p>{error.message}</p>
      {#if error.detail}
        <p class="engine__detail mono">{error.detail}</p>
      {/if}
      {#if error.action}
        <div class="engine__command">
          <code class="mono">{error.action}</code>
          <IconButton
            label="Copiar comando"
            title="Copiar comando"
            onclick={() => void copyAction()}
          >
            <Copy class="icon icon--sm" aria-hidden="true" />
          </IconButton>
        </div>
      {/if}
    </div>
  {/if}
</div>

<ConfirmDialog
  bind:open={stopOpen}
  title="Detener el motor de Docker"
  message="Se apagará el motor y con él todos los contenedores de todos los proyectos. La vista dejará de recibir datos hasta que lo inicies de nuevo."
  confirmLabel="Detener motor"
  {busy}
  onconfirm={() => void run("stop")}
/>

<style>
  .engine {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .engine__hint {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .engine__actions {
    display: flex;
    gap: var(--control-gap);
  }

  .engine__error {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
  }

  .engine__detail {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    overflow-wrap: anywhere;
  }

  .engine__command {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-1) var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-field-bg);
    color: var(--color-text);
  }

  .engine__command code {
    min-width: 0;
    overflow: auto;
    white-space: nowrap;
  }
</style>

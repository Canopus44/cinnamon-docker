<script lang="ts">
  import { Boxes, CirclePlay, Copy, RefreshCw } from "lucide-svelte";
  import { engineStart, normalizeError } from "../api/client";
  import Button from "../components/Button.svelte";
  import IconButton from "../components/IconButton.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { resources } from "../stores/resources.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import { copyText } from "./settings/clipboard";

  const isMac = /Mac/i.test(navigator.platform) || /Macintosh/i.test(navigator.userAgent);
  const isWindows = /Win/i.test(navigator.platform);
  const isLinux = !isMac && !isWindows;

  const startCommand = "sudo systemctl start docker";
  const groupCommand = "sudo usermod -aG docker $USER";

  let starting = $state(false);

  const statusError = $derived(daemon.status?.error ?? daemon.error);

  const title = $derived.by(() => {
    if (daemon.hasPermissionError) return "Sin permiso para el socket";
    if (daemon.isStopped) return "Docker no está en ejecución";
    return "No se pudo conectar con Docker";
  });

  const message = $derived(statusError?.message ?? "El daemon de Docker no respondió.");

  const commands = $derived.by(() => {
    if (daemon.hasPermissionError) return [groupCommand];
    if (daemon.isStopped && isLinux) return [startCommand];
    return [];
  });

  const canManageEngine = $derived(daemon.status?.canManageEngine === true);

  async function copy(text: string): Promise<void> {
    const copied = await copyText(text);
    toasts.push(
      copied
        ? { kind: "success", title: "Comando copiado" }
        : { kind: "error", title: "No se pudo copiar el comando" },
    );
  }

  async function startEngine(): Promise<void> {
    starting = true;
    try {
      const status = await engineStart();
      daemon.apply(status);
      await resources.loadAll();
      toasts.push({
        kind: "success",
        title: "Motor iniciado",
        message:
          status.state === "running"
            ? `Docker ${status.version ?? "en ejecución"}`.trim()
            : "El motor no está en ejecución todavía",
      });
    } catch (caught) {
      const error = normalizeError(caught);
      toasts.push({
        kind: "error",
        title: "No se pudo iniciar el motor",
        message: error.action ?? error.message,
      });
    } finally {
      starting = false;
    }
  }
</script>

<section class="daemon-off" aria-labelledby="daemon-off-title">
  <div class="daemon-off__card">
    <span class="daemon-off__icon" aria-hidden="true">
      <Boxes class="icon icon--lg" />
    </span>

    <h2 class="daemon-off__title" id="daemon-off-title">{title}</h2>
    <p class="daemon-off__message">{message}</p>

    {#if statusError?.detail}
      <details class="daemon-off__details">
        <summary>Detalles técnicos</summary>
        <pre class="mono">{statusError.detail}</pre>
      </details>
    {/if}

    {#if commands.length > 0}
      <div class="daemon-off__help">
        <p class="daemon-off__help-title">
          {#if daemon.hasPermissionError}
            Añade tu usuario al grupo docker y cierra la sesión para que se aplique:
          {:else}
            En Linux, arranca el servicio:
          {/if}
        </p>
        {#each commands as command (command)}
          <div class="daemon-off__command">
            <code class="mono">{command}</code>
            <IconButton
              label={`Copiar ${command}`}
              title="Copiar comando"
              onclick={() => void copy(command)}
            >
              <Copy class="icon icon--sm" aria-hidden="true" />
            </IconButton>
          </div>
        {/each}
        {#if daemon.hasPermissionError}
          <p class="daemon-off__hint">
            Cierra la sesión y vuelve a entrar para que el grupo nuevo tenga efecto.
          </p>
        {/if}
      </div>
    {:else if daemon.isStopped}
      <p class="daemon-off__help-title">Abre Docker Desktop y espera a que el motor arranque.</p>
    {/if}

    {#if statusError?.action && !daemon.hasPermissionError}
      <p class="daemon-off__hint">{statusError.action}</p>
    {/if}

    <p class="daemon-off__hint">Reintentando cada 10 s mientras el motor no responda.</p>

    <div class="daemon-off__actions">
      <Button loading={daemon.loading} onclick={() => void daemon.retry()}>
        {#snippet icon()}
          <RefreshCw class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Reintentar
      </Button>

      {#if canManageEngine}
        <Button
          variant="secondary"
          loading={starting}
          disabled={daemon.loading}
          onclick={() => void startEngine()}
        >
          {#snippet icon()}
            <CirclePlay class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Iniciar motor
        </Button>
      {/if}
    </div>
  </div>
</section>

<style>
  .daemon-off {
    display: flex;
    justify-content: center;
    padding: var(--space-8) var(--space-4);
  }

  .daemon-off__card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    width: min(100%, var(--layout-panel-width));
    padding: var(--space-6);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background: var(--color-surface-1);
    box-shadow: var(--shadow-1);
  }

  .daemon-off__icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--space-10);
    height: var(--space-10);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-2);
    color: var(--color-text-subtle);
  }

  .daemon-off__title {
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--leading-lg);
  }

  .daemon-off__message {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .daemon-off__details {
    width: 100%;
    color: var(--color-text-muted);
    font-size: var(--text-xs);
  }

  .daemon-off__details pre {
    margin-top: var(--space-2);
    overflow: auto;
    white-space: pre-wrap;
    word-break: break-word;
  }

  .daemon-off__help {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    width: 100%;
  }

  .daemon-off__help-title {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .daemon-off__command {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-1) var(--space-1) var(--space-1) var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-field-bg);
  }

  .daemon-off__command code {
    min-width: 0;
    overflow: auto;
    white-space: nowrap;
  }

  .daemon-off__hint {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .daemon-off__actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-gap);
  }
</style>

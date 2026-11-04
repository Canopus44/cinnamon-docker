<script lang="ts">
  import { Boxes, Copy, RefreshCw } from "lucide-svelte";
  import Button from "../components/Button.svelte";
  import IconButton from "../components/IconButton.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import { toasts } from "../stores/toasts.svelte";

  const isMac = /Mac/i.test(navigator.platform) || /Macintosh/i.test(navigator.userAgent);
  const isWindows = /Win/i.test(navigator.platform);
  const isLinux = !isMac && !isWindows;

  const startCommand = "sudo systemctl start docker";
  const groupCommand = "sudo usermod -aG docker $USER";

  const title = $derived.by(() => {
    if (daemon.hasPermissionError) return "Sin permiso para el socket";
    if (daemon.isStopped) return "Docker no está en ejecución";
    return "No se pudo conectar con Docker";
  });

  const message = $derived(
    daemon.error?.message ??
      daemon.status?.error?.message ??
      "El daemon de Docker no respondió.",
  );

  const commands = $derived(
    daemon.hasPermissionError ? [groupCommand] : [startCommand, groupCommand],
  );

  async function copy(text: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(text);
      toasts.push({ kind: "success", title: "Comando copiado" });
      return;
    } catch {
      const area = document.createElement("textarea");
      area.value = text;
      area.setAttribute("readonly", "");
      area.style.position = "fixed";
      area.style.opacity = "0";
      document.body.appendChild(area);
      area.select();
      const copied = document.execCommand("copy");
      area.remove();
      if (copied) {
        toasts.push({ kind: "success", title: "Comando copiado" });
      } else {
        toasts.push({ kind: "error", title: "No se pudo copiar el comando" });
      }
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

    {#if daemon.error?.detail}
      <details class="daemon-off__details">
        <summary>Detalles técnicos</summary>
        <pre class="mono">{daemon.error.detail}</pre>
      </details>
    {/if}

    {#if isLinux}
      <div class="daemon-off__help">
        <p class="daemon-off__help-title">En Linux:</p>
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
      </div>
    {:else}
      <p class="daemon-off__help-title">Abre Docker Desktop y espera a que el motor arranque.</p>
    {/if}

    {#if daemon.error?.action}
      <p class="daemon-off__hint">{daemon.error.action}</p>
    {/if}

    <Button loading={daemon.loading} onclick={() => void daemon.retry()}>
      {#snippet icon()}
        <RefreshCw class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      Reintentar
    </Button>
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
</style>

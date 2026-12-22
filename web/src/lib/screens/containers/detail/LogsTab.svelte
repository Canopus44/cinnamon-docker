<script lang="ts">
  import { SearchAddon } from "@xterm/addon-search";
  import { Terminal } from "@xterm/xterm";
  import "@xterm/xterm/css/xterm.css";
  import { ArrowDown, ArrowUp, ChevronsDown, Copy, Download, Eraser } from "lucide-svelte";
  import { onMount } from "svelte";
  import { exportContainerLogs, normalizeError } from "../../../api/client";
  import { logsStart, logsStop } from "../../../api/streams";
  import type { AppError, LogEvent } from "../../../api/types";
  import Button from "../../../components/Button.svelte";
  import ErrorState from "../../../components/ErrorState.svelte";
  import IconButton from "../../../components/IconButton.svelte";
  import SearchField from "../../../components/SearchField.svelte";
  import Switch from "../../../components/Switch.svelte";
  import Toolbar from "../../../components/Toolbar.svelte";
  import { settings } from "../../../stores/settings.svelte";
  import { toasts } from "../../../stores/toasts.svelte";
  import { terminalFont, terminalTheme } from "./terminalTheme";

  type Props = {
    containerId: string;
    running: boolean;
  };

  let { containerId, running }: Props = $props();

  let host = $state<HTMLDivElement | null>(null);
  let follow = $state(false);
  let timestamps = $state(false);
  let query = $state("");
  let autoScroll = $state(true);
  let streaming = $state(false);
  let error = $state<AppError | null>(null);
  let exporting = $state(false);

  let term: Terminal | null = null;
  let searchAddon: SearchAddon | null = null;
  let sessionId: string | null = null;
  let generation = 0;
  let disposed = false;

  const live = $derived(running && streaming && follow && autoScroll);

  function streamError(message: string | null): AppError {
    return {
      code: "stream",
      message: message ?? "La sesión de logs terminó con un error",
      detail: null,
      action: null,
      retryable: true,
    };
  }

  function stopStream(): void {
    generation += 1;
    streaming = false;
    const current = sessionId;
    sessionId = null;
    if (current) void logsStop(current).catch(() => undefined);
  }

  async function startStream(reset = false): Promise<void> {
    stopStream();
    error = null;

    const terminal = term;
    if (!terminal) return;
    if (reset) terminal.reset();

    streaming = true;
    const currentGeneration = generation;

    try {
      const nextSession = await logsStart(
        containerId,
        { follow: running && follow, timestamps, tail: 200 },
        (event) => handleEvent(currentGeneration, event),
      );
      if (disposed || currentGeneration !== generation) {
        void logsStop(nextSession).catch(() => undefined);
        return;
      }
      sessionId = nextSession;
    } catch (caught) {
      if (disposed || currentGeneration !== generation) return;
      streaming = false;
      error = normalizeError(caught);
    }
  }

  function handleEvent(currentGeneration: number, event: LogEvent): void {
    const terminal = term;
    if (disposed || currentGeneration !== generation || !terminal) return;

    if (event.kind === "line") {
      terminal.write(event.text);
      if (autoScroll) terminal.scrollToBottom();
      return;
    }

    if (event.kind === "error") {
      sessionId = null;
      streaming = false;
      error = streamError(event.message);
      return;
    }

    if (event.kind === "end") {
      sessionId = null;
      streaming = false;
    }
  }

  function onFollowChange(checked: boolean): void {
    follow = checked;
    if (checked) autoScroll = true;
    void startStream(true);
  }

  function onTimestampsChange(checked: boolean): void {
    timestamps = checked;
    void startStream(true);
  }

  function clearTerminal(): void {
    term?.reset();
  }

  function goToEnd(): void {
    autoScroll = true;
    term?.scrollToBottom();
    if (running && !follow) {
      follow = true;
      void startStream(true);
    }
  }

  async function copySelection(): Promise<void> {
    const text = term?.getSelection() ?? "";
    if (!text) {
      toasts.push({ kind: "info", title: "No hay texto seleccionado" });
      return;
    }

    try {
      await navigator.clipboard.writeText(text);
      toasts.push({ kind: "success", title: "Selección copiada" });
    } catch {
      toasts.push({ kind: "error", title: "No se pudo copiar la selección" });
    }
  }

  function bufferText(): string {
    const terminal = term;
    if (!terminal) return "";
    const buffer = terminal.buffer.active;
    const lines: string[] = [];
    for (let index = 0; index < buffer.length; index += 1) {
      lines.push(buffer.getLine(index)?.translateToString(true) ?? "");
    }
    return lines.join("\n").trimEnd();
  }

  async function copyAll(): Promise<void> {
    const text = bufferText();
    if (!text) {
      toasts.push({ kind: "info", title: "No hay logs para copiar" });
      return;
    }

    try {
      await navigator.clipboard.writeText(text);
      toasts.push({ kind: "success", title: "Logs copiados" });
    } catch {
      toasts.push({ kind: "error", title: "No se pudieron copiar los logs" });
    }
  }

  async function exportLogs(): Promise<void> {
    if (exporting) return;
    exporting = true;

    try {
      const exported = await exportContainerLogs(containerId, timestamps, settings.logBuffer);
      if (exported.bytes === 0) {
        toasts.push({
          kind: "info",
          title: "El contenedor no tiene logs",
          message: exported.path,
        });
        return;
      }
      toasts.push({ kind: "success", title: "Logs exportados", message: exported.path });
    } catch (caught) {
      const failure = normalizeError(caught);
      toasts.push({
        kind: "error",
        title: failure.message,
        message: [failure.detail, failure.action].filter(Boolean).join(" ") || undefined,
      });
    } finally {
      exporting = false;
    }
  }

  function findNext(): void {
    const value = query.trim();
    if (value) searchAddon?.findNext(value, { incremental: true });
  }

  function findPrevious(): void {
    const value = query.trim();
    if (value) searchAddon?.findPrevious(value);
  }

  onMount(() => {
    const element = host;
    if (!element) return;

    const font = terminalFont();
    const terminal = new Terminal({
      scrollback: settings.logBuffer,
      convertEol: true,
      disableStdin: true,
      cursorBlink: false,
      theme: terminalTheme(),
      fontFamily: font.fontFamily,
      fontSize: font.fontSize,
    });
    const search = new SearchAddon();
    terminal.loadAddon(search);
    terminal.open(element);

    term = terminal;
    searchAddon = search;

    follow = running;

    terminal.onScroll(() => {
      const buffer = terminal.buffer.active;
      autoScroll = buffer.viewportY >= buffer.baseY;
    });

    void startStream();

    return () => {
      disposed = true;
      stopStream();
      terminal.dispose();
      term = null;
      searchAddon = null;
    };
  });
</script>

<div class="logs">
  <Toolbar>
    {#snippet search()}
      <SearchField
        bind:value={query}
        label="Buscar en los logs"
        placeholder="Buscar en los logs"
      />
    {/snippet}

    {#snippet filters()}
      <Switch label="Seguir" checked={follow} disabled={!running} onchange={onFollowChange} />
      <Switch
        label="Marcas de tiempo"
        checked={timestamps}
        onchange={onTimestampsChange}
      />
    {/snippet}

    {#snippet actions()}
      <span class="logs__status" class:logs__status--live={live}>
        {live ? "En vivo" : "Pausado"}
      </span>
      <IconButton label="Coincidencia anterior" title="Coincidencia anterior" onclick={findPrevious}>
        <ArrowUp class="icon icon--sm" aria-hidden="true" />
      </IconButton>
      <IconButton label="Coincidencia siguiente" title="Coincidencia siguiente" onclick={findNext}>
        <ArrowDown class="icon icon--sm" aria-hidden="true" />
      </IconButton>
      <IconButton label="Copiar selección" title="Copiar selección" onclick={() => void copySelection()}>
        <Copy class="icon icon--sm" aria-hidden="true" />
      </IconButton>
      <IconButton label="Limpiar logs" title="Limpiar logs" onclick={clearTerminal}>
        <Eraser class="icon icon--sm" aria-hidden="true" />
      </IconButton>
      <Button
        size="sm"
        variant="secondary"
        disabled={exporting}
        onclick={() => void copyAll()}
        title={`Copia hasta las últimas ${settings.logBuffer} líneas del buffer del terminal`}
      >
        Copiar todo
      </Button>
      <Button
        size="sm"
        variant="secondary"
        loading={exporting}
        ariaLabel={exporting ? "Exportando logs" : "Exportar logs"}
        onclick={() => void exportLogs()}
        title={`Exporta hasta las últimas ${settings.logBuffer} líneas del buffer configurado; no es un historial ilimitado`}
      >
        {#snippet icon()}
          <Download class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Exportar
      </Button>
    {/snippet}
  </Toolbar>

  {#if !running}
    <p class="logs__note">Contenedor detenido; el stream no sigue.</p>
  {/if}

  {#if error}
    <ErrorState
      title="No se pudieron leer los logs"
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button variant="secondary" onclick={() => void startStream(true)}>Reintentar</Button>
      {/snippet}
    </ErrorState>
  {/if}

  <div class="logs__viewport">
    <div class="logs__terminal" bind:this={host}></div>

    {#if !autoScroll}
      <div class="logs__jump">
        <Button size="sm" variant="secondary" onclick={goToEnd}>
          {#snippet icon()}
            <ChevronsDown class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Ir al final
        </Button>
      </div>
    {/if}
  </div>
</div>

<style>
  .logs {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .logs__status {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .logs__status--live {
    color: var(--color-running-ink);
  }

  .logs__note {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .logs__viewport {
    position: relative;
    min-width: 0;
  }

  .logs__terminal {
    height: var(--panel-code-height);
    min-height: var(--space-12);
    padding: var(--space-2);
    overflow: hidden;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .logs__jump {
    position: absolute;
    right: var(--space-4);
    bottom: var(--space-4);
  }
</style>

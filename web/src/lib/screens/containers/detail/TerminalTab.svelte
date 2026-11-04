<script lang="ts">
  import { FitAddon } from "@xterm/addon-fit";
  import { Terminal } from "@xterm/xterm";
  import "@xterm/xterm/css/xterm.css";
  import { Copy, Eraser, RotateCw, Terminal as TerminalIcon } from "lucide-svelte";
  import { containerStart, normalizeError } from "../../../api/client";
  import {
    terminalClose,
    terminalInput,
    terminalOpen,
    terminalResize,
  } from "../../../api/streams";
  import type { TerminalEvent } from "../../../api/types";
  import Button from "../../../components/Button.svelte";
  import EmptyState from "../../../components/EmptyState.svelte";
  import Select from "../../../components/Select.svelte";
  import Toolbar from "../../../components/Toolbar.svelte";
  import { resources } from "../../../stores/resources.svelte";
  import { settings } from "../../../stores/settings.svelte";
  import { toasts } from "../../../stores/toasts.svelte";
  import { terminalFont, terminalTheme } from "./terminalTheme";

  type Props = {
    containerId: string;
    running: boolean;
  };

  let { containerId, running }: Props = $props();

  const shellOptions = [
    { value: "auto", label: "auto" },
    { value: "/bin/bash", label: "/bin/bash" },
    { value: "/bin/sh", label: "/bin/sh" },
  ];

  let host = $state<HTMLDivElement | null>(null);
  let shell = $state<string>(settings.defaultShell);
  let connecting = $state(false);
  let starting = $state(false);
  let errorMessage = $state<string | null>(null);

  let reconnectHandler: (() => void) | null = null;
  let copyHandler: (() => void) | null = null;
  let clearHandler: (() => void) | null = null;

  async function startContainer(): Promise<void> {
    if (starting) return;
    starting = true;
    try {
      await containerStart(containerId);
      await resources.refresh("containers");
      toasts.push({ kind: "success", title: "Contenedor iniciado" });
    } catch (caught) {
      const error = normalizeError(caught);
      toasts.push({
        kind: "error",
        title: error.message,
        message: error.detail ?? undefined,
      });
    } finally {
      starting = false;
    }
  }

  function handleReconnect(): void {
    reconnectHandler?.();
  }

  $effect(() => {
    if (!running) return;
    const element = host;
    if (!element) return;

    const shellValue = shell;
    let disposed = false;
    let session: string | null = null;

    const font = terminalFont();
    const terminal = new Terminal({
      cursorBlink: true,
      theme: terminalTheme(),
      fontFamily: font.fontFamily,
      fontSize: font.fontSize,
    });
    const fitAddon = new FitAddon();
    terminal.loadAddon(fitAddon);
    terminal.open(element);

    function applyFit(): void {
      const dimensions = fitAddon.proposeDimensions();
      if (!dimensions || dimensions.cols < 1 || dimensions.rows < 1) return;
      fitAddon.fit();
    }

    applyFit();

    async function copySelection(): Promise<void> {
      const text = terminal.getSelection();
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

    async function pasteFromClipboard(): Promise<void> {
      if (!session) return;
      try {
        const text = await navigator.clipboard.readText();
        if (disposed || !text) return;
        terminal.paste(text);
      } catch {
        toasts.push({ kind: "error", title: "No se pudo leer el portapapeles" });
      }
    }

    function handleEvent(event: TerminalEvent): void {
      if (disposed) return;

      if (event.kind === "data") {
        terminal.write(event.data);
        return;
      }

      if (event.kind === "exit") {
        session = null;
        const code = event.code === null ? "desconocido" : String(event.code);
        terminal.write(`\r\n[sesión terminada: código ${code}]\r\n`);
        return;
      }

      if (event.kind === "error") {
        session = null;
        errorMessage = event.message ?? "La sesión de terminal terminó con un error";
      }
    }

    async function openSession(): Promise<void> {
      connecting = true;
      errorMessage = null;

      try {
        const nextSession = await terminalOpen(
          containerId,
          shellValue,
          terminal.cols,
          terminal.rows,
          handleEvent,
        );
        if (disposed) {
          void terminalClose(nextSession).catch(() => undefined);
          return;
        }
        session = nextSession;
        terminal.focus();
      } catch (caught) {
        if (disposed) return;
        const error = normalizeError(caught);
        errorMessage = error.detail ? `${error.message} (${error.detail})` : error.message;
      } finally {
        if (!disposed) connecting = false;
      }
    }

    const dataSubscription = terminal.onData((data) => {
      const current = session;
      if (!current) return;
      void terminalInput(current, data).catch(() => undefined);
    });

    terminal.attachCustomKeyEventHandler((event) => {
      if (event.type !== "keydown" || !event.ctrlKey || !event.shiftKey) return true;

      const key = event.key.toLowerCase();

      if (key === "c") {
        if (!terminal.getSelection()) return true;
        event.preventDefault();
        void copySelection();
        return false;
      }

      if (key === "v") {
        event.preventDefault();
        void pasteFromClipboard();
        return false;
      }

      return true;
    });

    const observer = new ResizeObserver(() => {
      applyFit();
      const current = session;
      if (current) {
        void terminalResize(current, terminal.cols, terminal.rows).catch(() => undefined);
      }
    });
    observer.observe(element);

    reconnectHandler = () => {
      const current = session;
      session = null;
      if (current) void terminalClose(current).catch(() => undefined);
      terminal.reset();
      void openSession();
    };
    copyHandler = () => void copySelection();
    clearHandler = () => terminal.clear();

    void openSession();

    return () => {
      disposed = true;
      reconnectHandler = null;
      copyHandler = null;
      clearHandler = null;
      observer.disconnect();
      dataSubscription.dispose();
      const current = session;
      session = null;
      if (current) void terminalClose(current).catch(() => undefined);
      terminal.dispose();
    };
  });
</script>

{#if !running}
  <EmptyState
    title="El contenedor no está en ejecución"
    description="Inicia el contenedor para abrir una terminal interactiva."
  >
    {#snippet icon()}
      <TerminalIcon class="icon icon--lg" aria-hidden="true" />
    {/snippet}
    {#snippet action()}
      <Button variant="secondary" loading={starting} onclick={() => void startContainer()}>
        Iniciar
      </Button>
    {/snippet}
  </EmptyState>
{:else}
  <div class="terminal">
    <Toolbar>
      {#snippet filters()}
        <div class="terminal__shell">
          <Select label="Shell" options={shellOptions} bind:value={shell} disabled={connecting} />
        </div>
      {/snippet}

      {#snippet actions()}
        <span class="terminal__state" aria-live="polite">
          {connecting ? "Conectando" : "Sesión activa"}
        </span>
        <Button
          size="sm"
          variant="secondary"
          disabled={connecting}
          onclick={handleReconnect}
        >
          {#snippet icon()}
            <RotateCw class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Reconectar
        </Button>
        <Button size="sm" variant="secondary" onclick={() => copyHandler?.()}>
          {#snippet icon()}
            <Copy class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Copiar selección
        </Button>
        <Button size="sm" variant="secondary" onclick={() => clearHandler?.()}>
          {#snippet icon()}
            <Eraser class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Limpiar
        </Button>
      {/snippet}
    </Toolbar>

    {#if errorMessage}
      <div class="terminal__error" role="alert">
        <p>{errorMessage}</p>
        <Button size="sm" variant="secondary" disabled={connecting} onclick={handleReconnect}>
          Reconectar
        </Button>
      </div>
    {/if}

    <div class="terminal__host" bind:this={host}></div>
  </div>
{/if}

<style>
  .terminal {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .terminal__shell {
    min-width: var(--toolbar-search-min-width);
  }

  .terminal__state {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .terminal__error {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-3);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
  }

  .terminal__host {
    height: var(--panel-code-height);
    min-height: var(--space-12);
    padding: var(--space-2);
    overflow: hidden;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }
</style>

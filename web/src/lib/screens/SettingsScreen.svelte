<script lang="ts">
  import { LogOut, RefreshCw } from "lucide-svelte";
  import { appQuit, normalizeError } from "../api/client";
  import Button from "../components/Button.svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import PageHeader from "../components/PageHeader.svelte";
  import SegmentedControl from "../components/SegmentedControl.svelte";
  import Select from "../components/Select.svelte";
  import { daemon } from "../stores/daemon.svelte";
  import {
    settings,
    type ContrastMode,
    type DefaultShell,
    type LogBufferSize,
    type MotionMode,
    type RefreshInterval,
    type ThemeMode,
    type TransparencyMode,
  } from "../stores/settings.svelte";
  import { toasts } from "../stores/toasts.svelte";
  import EngineSection from "./settings/EngineSection.svelte";
  import StorageSection from "./settings/StorageSection.svelte";

  const themeValues = ["system", "light", "dark"] as const;
  const motionValues = ["system", "reduced"] as const;
  const transparencyValues = ["system", "reduced"] as const;
  const contrastValues = ["system", "more"] as const;
  const shellValues = ["auto", "/bin/bash", "/bin/sh"] as const;
  const logValues = [10000, 50000, 100000] as const;
  const refreshValues = [30000, 60000, 120000, 300000] as const;

  const themeOptions = [
    { value: "system", label: "Sistema" },
    { value: "light", label: "Claro" },
    { value: "dark", label: "Oscuro" },
  ];

  const motionOptions = [
    { value: "system", label: "Sistema" },
    { value: "reduced", label: "Reducido" },
  ];

  const transparencyOptions = [
    { value: "system", label: "Sistema" },
    { value: "reduced", label: "Reducida" },
  ];

  const contrastOptions = [
    { value: "system", label: "Sistema" },
    { value: "more", label: "Más contraste" },
  ];

  const shellOptions = [
    { value: "auto", label: "Automático" },
    { value: "/bin/bash", label: "/bin/bash" },
    { value: "/bin/sh", label: "/bin/sh" },
  ];

  const logOptions = [
    { value: "10000", label: "10 000 líneas" },
    { value: "50000", label: "50 000 líneas" },
    { value: "100000", label: "100 000 líneas" },
  ];

  const refreshOptions = [
    { value: "30000", label: "30 s" },
    { value: "60000", label: "1 min" },
    { value: "120000", label: "2 min" },
    { value: "300000", label: "5 min" },
  ];

  let quitOpen = $state(false);
  let quitting = $state(false);

  function isOneOf<T extends string | number>(
    value: string | number,
    values: readonly T[],
  ): value is T {
    return (values as readonly (string | number)[]).includes(value);
  }

  function setTheme(value: string): void {
    if (isOneOf<ThemeMode>(value, themeValues)) settings.setThemeMode(value);
  }

  function setMotion(value: string): void {
    if (isOneOf<MotionMode>(value, motionValues)) settings.setMotionMode(value);
  }

  function setTransparency(value: string): void {
    if (isOneOf<TransparencyMode>(value, transparencyValues)) {
      settings.setTransparencyMode(value);
    }
  }

  function setContrast(value: string): void {
    if (isOneOf<ContrastMode>(value, contrastValues)) settings.setContrastMode(value);
  }

  function setShell(value: string): void {
    if (isOneOf<DefaultShell>(value, shellValues)) settings.setDefaultShell(value);
  }

  function setLogBuffer(value: string): void {
    const size = Number(value);
    if (isOneOf<LogBufferSize>(size, logValues)) settings.setLogBuffer(size);
  }

  function setRefreshInterval(value: string): void {
    const interval = Number(value);
    if (isOneOf<RefreshInterval>(interval, refreshValues)) {
      settings.setRefreshInterval(interval);
    }
  }

  async function quit(): Promise<void> {
    quitting = true;
    try {
      await appQuit();
    } catch (caught) {
      const error = normalizeError(caught);
      toasts.push({
        kind: "error",
        title: "No se pudo cerrar la aplicación",
        message: error.message,
      });
    } finally {
      quitting = false;
      quitOpen = false;
    }
  }

  const stateLabel = $derived.by(() => {
    if (daemon.loading && !daemon.status) return "Conectando";
    switch (daemon.status?.state) {
      case "running":
        return "En ejecución";
      case "stopped":
        return "Detenido";
      case "permissionDenied":
        return "Sin permiso para el socket";
      case "error":
        return "Error de conexión";
      default:
        return "Conectando";
    }
  });

  const canManageEngine = $derived(daemon.status?.canManageEngine === true);
</script>

<PageHeader title="Ajustes" subtitle="Preferencias de la interfaz y conexión con Docker." />

<div class="settings">
  <section class="settings__section" aria-labelledby="settings-appearance">
    <h2 class="settings__title" id="settings-appearance">Apariencia</h2>

    <div class="settings__row">
      <div class="settings__label">
        <p>Tema</p>
        <p class="settings__hint">Sigue el sistema o fija claro u oscuro.</p>
      </div>
      <SegmentedControl
        label="Tema"
        options={themeOptions}
        value={settings.themeMode}
        onchange={setTheme}
      />
    </div>

    <div class="settings__row">
      <div class="settings__label">
        <p>Movimiento</p>
        <p class="settings__hint">Reduce las animaciones de la interfaz.</p>
      </div>
      <SegmentedControl
        label="Movimiento"
        options={motionOptions}
        value={settings.motionMode}
        onchange={setMotion}
      />
    </div>

    <div class="settings__row">
      <div class="settings__label">
        <p>Transparencia</p>
        <p class="settings__hint">Desactiva los materiales translúcidos.</p>
      </div>
      <SegmentedControl
        label="Transparencia"
        options={transparencyOptions}
        value={settings.transparencyMode}
        onchange={setTransparency}
      />
    </div>

    <div class="settings__row">
      <div class="settings__label">
        <p>Contraste</p>
        <p class="settings__hint">Refuerza bordes y texto secundario.</p>
      </div>
      <SegmentedControl
        label="Contraste"
        options={contrastOptions}
        value={settings.contrastMode}
        onchange={setContrast}
      />
    </div>
  </section>

  <section class="settings__section" aria-labelledby="settings-terminal">
    <h2 class="settings__title" id="settings-terminal">Terminal</h2>

    <div class="settings__row">
      <div class="settings__field">
        <Select
          label="Shell por defecto"
          options={shellOptions}
          value={settings.defaultShell}
          hint="Se usa al abrir una terminal en un contenedor."
          onchange={setShell}
        />
      </div>
    </div>
  </section>

  <section class="settings__section" aria-labelledby="settings-logs">
    <h2 class="settings__title" id="settings-logs">Logs</h2>

    <div class="settings__row">
      <div class="settings__field">
        <Select
          label="Buffer de logs"
          options={logOptions}
          value={String(settings.logBuffer)}
          hint="Máximo de líneas mantenidas en la vista de logs."
          onchange={setLogBuffer}
        />
      </div>
    </div>
  </section>

  <section class="settings__section" aria-labelledby="settings-refresh">
    <h2 class="settings__title" id="settings-refresh">Actualización</h2>

    <div class="settings__row">
      <div class="settings__field">
        <Select
          label="Auto-refresco"
          options={refreshOptions}
          value={String(settings.refreshInterval)}
          hint="Frecuencia con la que se recargan los recursos cuando no hay eventos del daemon."
          onchange={setRefreshInterval}
        />
      </div>
    </div>
  </section>

  <section class="settings__section" aria-labelledby="settings-docker">
    <h2 class="settings__title" id="settings-docker">Docker</h2>

    <dl class="settings__facts">
      <div>
        <dt>Estado</dt>
        <dd>{stateLabel}</dd>
      </div>
      <div>
        <dt>Versión</dt>
        <dd class="mono">{daemon.status?.version ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>API</dt>
        <dd class="mono">{daemon.status?.apiVersion ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>Sistema</dt>
        <dd class="mono">
          {daemon.status?.os ?? "No disponible"} / {daemon.status?.arch ?? "No disponible"}
        </dd>
      </div>
      <div>
        <dt>Nombre</dt>
        <dd class="mono truncate">{daemon.status?.name ?? "No disponible"}</dd>
      </div>
    </dl>

    {#if daemon.error}
      <p class="settings__error" role="alert">{daemon.error.message}</p>
    {/if}

    <div class="settings__actions">
      <Button
        size="sm"
        variant="secondary"
        loading={daemon.loading}
        onclick={() => void daemon.retry()}
      >
        {#snippet icon()}
          <RefreshCw class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Reintentar
      </Button>
    </div>
  </section>

  <section class="settings__section" aria-labelledby="settings-storage">
    <h2 class="settings__title" id="settings-storage">Almacenamiento</h2>
    <StorageSection />
  </section>

  {#if canManageEngine}
    <section class="settings__section" aria-labelledby="settings-engine">
      <h2 class="settings__title" id="settings-engine">Motor</h2>
      <EngineSection />
    </section>
  {/if}

  <section class="settings__section" aria-labelledby="settings-about">
    <h2 class="settings__title" id="settings-about">Acerca de</h2>
    <p class="settings__hint">
      Versión, licencia y enlace al repositorio en <a href="#/about">Acerca de</a>.
    </p>

    <div class="settings__actions">
      <Button size="sm" variant="secondary" disabled={quitting} onclick={() => (quitOpen = true)}>
        {#snippet icon()}
          <LogOut class="icon icon--sm" aria-hidden="true" />
        {/snippet}
        Salir de Docker Cinnamon
      </Button>
    </div>
    <p class="settings__hint">
      Cierra la ventana y la aplicación. Los contenedores en marcha siguen funcionando.
    </p>
  </section>
</div>

<ConfirmDialog
  bind:open={quitOpen}
  title="Salir de Docker Cinnamon"
  message="Se cerrará la aplicación. El motor y los contenedores en marcha seguirán funcionando."
  confirmLabel="Salir"
  busy={quitting}
  onconfirm={() => void quit()}
/>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-top: var(--space-5);
    max-width: var(--layout-content-max);
  }

  .settings__section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .settings__title {
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
  }

  .settings__row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
    min-width: 0;
    padding-top: var(--space-3);
    border-top: var(--border-width) solid var(--color-border);
  }

  .settings__label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    font-size: var(--text-sm);
  }

  .settings__hint {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .settings__field {
    width: min(100%, var(--layout-panel-width));
  }

  .settings__facts {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-1) var(--space-4);
    font-size: var(--text-sm);
  }

  .settings__facts > div {
    display: contents;
  }

  .settings__facts dt {
    color: var(--color-text-subtle);
  }

  .settings__facts dd {
    min-width: 0;
  }

  .settings__error {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
  }

  .settings__actions {
    display: flex;
    gap: var(--control-gap);
  }
</style>

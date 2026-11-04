<script lang="ts">
  import { daemon } from "../stores/daemon.svelte";
  import Button from "./Button.svelte";
  import Popover from "./Popover.svelte";

  let open = $state(false);

  type Tone = "running" | "neutral" | "warning" | "danger";

  const visual = $derived.by(() => {
    if (daemon.loading && !daemon.status) {
      return { label: "Conectando", tone: "warning" as Tone };
    }
    switch (daemon.status?.state) {
      case "running":
        return { label: "Docker en ejecución", tone: "running" as Tone };
      case "stopped":
        return { label: "Docker detenido", tone: "neutral" as Tone };
      case "permissionDenied":
        return { label: "Sin permiso para Docker", tone: "danger" as Tone };
      case "error":
        return { label: "Error de Docker", tone: "danger" as Tone };
      default:
        return { label: "Conectando", tone: "warning" as Tone };
    }
  });

  const status = $derived(daemon.status);

  function toggle(): void {
    open = !open;
    if (open) void daemon.refresh();
  }
</script>

<Popover bind:open label="Estado de Docker" placement="bottom-end">
  {#snippet trigger()}
    <button
      type="button"
      class="daemon-trigger"
      aria-haspopup="dialog"
      aria-expanded={open ? "true" : "false"}
      onclick={toggle}
    >
      <span class="daemon-trigger__dot daemon-trigger__dot--{visual.tone}"></span>
      <span class="daemon-trigger__label">{visual.label}</span>
    </button>
  {/snippet}

  <div class="daemon-panel">
    <header class="daemon-panel__header">
      <span class="daemon-panel__dot daemon-panel__dot--{visual.tone}"></span>
      <p class="daemon-panel__title">{visual.label}</p>
    </header>

    <dl class="daemon-panel__facts">
      <div>
        <dt>Versión</dt>
        <dd class="mono">{status?.version ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>API</dt>
        <dd class="mono">{status?.apiVersion ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>Sistema</dt>
        <dd>{status?.os ?? "No disponible"} / {status?.arch ?? "No disponible"}</dd>
      </div>
      <div>
        <dt>Nombre</dt>
        <dd class="truncate">{status?.name ?? "No disponible"}</dd>
      </div>
    </dl>

    {#if daemon.error}
      <div class="daemon-panel__error" role="alert">
        <p>{daemon.error.message}</p>
        {#if daemon.error.action}
          <p class="daemon-panel__action">{daemon.error.action}</p>
        {/if}
      </div>
    {/if}

    <div class="daemon-panel__actions">
      <Button
        size="sm"
        variant="secondary"
        loading={daemon.loading}
        onclick={() => void daemon.retry()}
      >
        Reintentar
      </Button>
      <a class="daemon-panel__link" href="#/settings" onclick={() => (open = false)}>Ajustes</a>
    </div>
  </div>
</Popover>

<style>
  .daemon-trigger {
    display: inline-flex;
    align-items: center;
    gap: var(--control-gap-tight);
    height: var(--control-height-md);
    padding: 0 var(--control-padding-x-md);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-full);
    background: var(--color-surface-2);
    color: var(--color-text);
    font-size: var(--text-sm);
    white-space: nowrap;
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      border-color var(--duration-fast) var(--ease-standard);
  }

  .daemon-trigger:hover {
    background: var(--color-surface-3);
    border-color: var(--color-border-strong);
  }

  .daemon-trigger__dot,
  .daemon-panel__dot {
    width: var(--icon-size-xs);
    height: var(--icon-size-xs);
    border-radius: var(--radius-full);
    background: var(--color-neutral);
  }

  .daemon-trigger__dot--running,
  .daemon-panel__dot--running {
    background: var(--color-running);
  }

  .daemon-trigger__dot--warning,
  .daemon-panel__dot--warning {
    background: var(--color-warning);
  }

  .daemon-trigger__dot--danger,
  .daemon-panel__dot--danger {
    background: var(--color-danger);
  }

  .daemon-panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .daemon-panel__header {
    display: flex;
    align-items: center;
    gap: var(--control-gap-tight);
  }

  .daemon-panel__title {
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
  }

  .daemon-panel__facts {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
    font-size: var(--text-sm);
  }

  .daemon-panel__facts > div {
    display: contents;
  }

  .daemon-panel__facts dt {
    color: var(--color-text-subtle);
  }

  .daemon-panel__facts dd {
    min-width: 0;
    color: var(--color-text);
  }

  .daemon-panel__error {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-sm);
    background: var(--color-danger-soft);
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
  }

  .daemon-panel__action {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
  }

  .daemon-panel__actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--control-gap);
  }

  .daemon-panel__link {
    font-size: var(--text-sm);
  }

  @media (max-width: 1000px) {
    .daemon-trigger__label {
      display: none;
    }

    .daemon-trigger {
      width: var(--control-height-md);
      justify-content: center;
      padding: 0;
    }
  }
</style>

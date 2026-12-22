<script lang="ts">
  import { untrack } from "svelte";
  import { networkConnect, normalizeError } from "../../api/client";
  import type { AppError } from "../../api/types";
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import Select from "../../components/Select.svelte";
  import Skeleton from "../../components/Skeleton.svelte";
  import { resources } from "../../stores/resources.svelte";
  import { toasts } from "../../stores/toasts.svelte";

  type Props = {
    open?: boolean;
    networkName: string;
    connectedIds?: string[];
    onconnected?: () => void;
  };

  let { open = $bindable(false), networkName, connectedIds = [], onconnected }: Props = $props();

  let selected = $state("");
  let busy = $state(false);
  let error = $state<AppError | null>(null);

  const loadingContainers = $derived(
    resources.loading.containers && resources.containers.length === 0,
  );
  const available = $derived(
    resources.containers.filter((container) => !connectedIds.includes(container.id)),
  );
  const options = $derived(
    available.map((container) => ({ value: container.id, label: container.name })),
  );
  const selectedName = $derived(
    resources.containers.find((container) => container.id === selected)?.name ?? "",
  );

  $effect(() => {
    if (!open) return;
    error = null;
    busy = false;
    selected = "";
    if (untrack(() => resources.containers.length === 0)) {
      void resources.loadContainers();
    }
  });

  $effect(() => {
    if (!open) return;
    if (selected && available.some((container) => container.id === selected)) return;
    selected = available[0]?.id ?? "";
  });

  async function connect(): Promise<void> {
    if (busy || !selected) return;
    const containerName = selectedName || selected;
    const containerId = selected;

    busy = true;
    error = null;

    try {
      await networkConnect(networkName, containerId);
      toasts.push({
        kind: "success",
        title: "Contenedor conectado",
        message: `${containerName} se conectó a ${networkName}.`,
      });
      open = false;
      onconnected?.();
    } catch (caught) {
      const next = normalizeError(caught);
      error = next;
      toasts.push({
        kind: "error",
        title: "No se pudo conectar el contenedor",
        message: next.action ?? next.message,
      });
    } finally {
      busy = false;
    }
  }
</script>

<Dialog
  bind:open
  title="Conectar contenedor"
  description={`Elige un contenedor para conectarlo a ${networkName}.`}
  {busy}
>
  <div class="connect">
    {#if loadingContainers}
      <Skeleton rows={2} />
    {:else if resources.containers.length === 0}
      <p class="connect__empty">No hay contenedores en el daemon.</p>
    {:else if available.length === 0}
      <p class="connect__empty">Todos los contenedores ya están conectados a esta red.</p>
    {:else}
      <Select label="Contenedor" options={options} bind:value={selected} disabled={busy} />
    {/if}

    {#if error}
      <p class="connect__error" role="alert">{error.message}</p>
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>Cancelar</Button>
    <Button
      variant="primary"
      loading={busy}
      disabled={!selected || available.length === 0}
      onclick={() => void connect()}
    >
      Conectar
    </Button>
  {/snippet}
</Dialog>

<style>
  .connect {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .connect__empty {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .connect__error {
    color: var(--color-danger-ink);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }
</style>

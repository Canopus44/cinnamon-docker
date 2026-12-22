<script lang="ts">
  import { containerInspect, normalizeError } from "../../../api/client";
  import type { AppError, ContainerDto, JsonValue } from "../../../api/types";
  import Button from "../../../components/Button.svelte";
  import ErrorState from "../../../components/ErrorState.svelte";
  import Skeleton from "../../../components/Skeleton.svelte";
  import { formatPorts } from "../../../containers/format";
  import {
    healthLabel,
    mountEntries,
    networkEntries,
    restartPolicyLabel,
  } from "./summary";

  type Props = {
    containerId: string;
    container: ContainerDto;
  };

  let { containerId, container }: Props = $props();

  let inspect = $state<JsonValue | null>(null);
  let loading = $state(false);
  let error = $state<AppError | null>(null);
  let request = 0;

  const ports = $derived(Array.isArray(container.ports) ? container.ports : []);
  const mounts = $derived(inspect === null ? [] : mountEntries(inspect));
  const networks = $derived(inspect === null ? [] : networkEntries(inspect));

  async function load(id: string): Promise<void> {
    const current = ++request;
    loading = true;
    error = null;
    inspect = null;

    try {
      const next = await containerInspect(id);
      if (current !== request) return;
      inspect = next;
    } catch (caught) {
      if (current !== request) return;
      error = normalizeError(caught);
    } finally {
      if (current === request) loading = false;
    }
  }

  $effect(() => {
    const id = containerId;
    void load(id);
    return () => {
      request += 1;
    };
  });
</script>

<div class="summary">
  <section class="card" aria-labelledby="summary-execution">
    <h2 class="card__title" id="summary-execution">Ejecución</h2>
    <dl class="facts">
      <div>
        <dt>Política de reinicio</dt>
        <dd>{restartPolicyLabel(container.restartPolicy)}</dd>
      </div>
      <div>
        <dt>Healthcheck</dt>
        <dd>{healthLabel(container.health)}</dd>
      </div>
    </dl>
  </section>

  <section class="card" aria-labelledby="summary-ports">
    <h2 class="card__title" id="summary-ports">Puertos</h2>
    {#if ports.length === 0}
      <p class="card__muted">Sin puertos publicados</p>
    {:else}
      <p class="ports mono">{formatPorts(ports)}</p>
    {/if}
  </section>

  {#if loading && inspect === null}
    <section class="card" aria-labelledby="summary-mounts">
      <h2 class="card__title" id="summary-mounts">Montajes</h2>
      <Skeleton rows={3} />
    </section>

    <section class="card" aria-labelledby="summary-networks">
      <h2 class="card__title" id="summary-networks">Redes</h2>
      <Skeleton rows={3} />
    </section>
  {:else if error}
    <ErrorState
      title="No se pudieron cargar montajes y redes"
      message={error.message}
      details={error.detail ?? undefined}
    >
      {#snippet action()}
        <Button variant="secondary" onclick={() => void load(containerId)}>Reintentar</Button>
      {/snippet}
    </ErrorState>
  {:else}
    <section class="card" aria-labelledby="summary-mounts">
      <h2 class="card__title" id="summary-mounts">Montajes</h2>
      {#if mounts.length === 0}
        <p class="card__muted">Sin montajes</p>
      {:else}
        <div class="table-wrap">
          <table class="data">
            <thead>
              <tr>
                <th scope="col">Tipo</th>
                <th scope="col">Origen</th>
                <th scope="col">Destino</th>
                <th scope="col">Modo</th>
              </tr>
            </thead>
            <tbody>
              {#each mounts as mount, index (`${mount.type}-${mount.destination}-${index}`)}
                <tr>
                  <td>{mount.type}</td>
                  <td>
                    <span class="mono">{mount.source}</span>
                    {#if mount.name}
                      <span class="data__sub mono">{mount.name}</span>
                    {/if}
                  </td>
                  <td class="mono">{mount.destination}</td>
                  <td>{mount.mode}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>

    <section class="card" aria-labelledby="summary-networks">
      <h2 class="card__title" id="summary-networks">Redes</h2>
      {#if networks.length === 0}
        <p class="card__muted">Sin redes</p>
      {:else}
        <div class="table-wrap">
          <table class="data">
            <thead>
              <tr>
                <th scope="col">Red</th>
                <th scope="col">IP</th>
                <th scope="col">Puerta de enlace</th>
              </tr>
            </thead>
            <tbody>
              {#each networks as network (network.name)}
                <tr>
                  <td>
                    <a href={`#/networks/${encodeURIComponent(network.name)}`}>{network.name}</a>
                  </td>
                  <td class="mono">{network.ip}</td>
                  <td class="mono">{network.gateway}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .summary {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    padding: var(--space-5);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .card__title {
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
  }

  .card__muted {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .facts {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    font-size: var(--text-sm);
  }

  .facts > div {
    display: contents;
  }

  .facts dt {
    color: var(--color-text-subtle);
  }

  .facts dd {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .ports {
    overflow-wrap: anywhere;
  }

  .table-wrap {
    max-width: 100%;
    overflow-x: auto;
  }

  .data {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-sm);
  }

  .data th {
    padding: var(--space-1) var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    text-align: left;
  }

  .data td {
    padding: var(--space-2);
    border-bottom: var(--border-width) solid var(--color-border);
    vertical-align: top;
    overflow-wrap: anywhere;
  }

  .data tr:last-child td {
    border-bottom: 0;
  }

  .data a {
    color: var(--color-info-ink);
  }

  .data a:hover {
    text-decoration: underline;
  }

  .data__sub {
    display: block;
    margin-top: var(--space-1);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  @media (max-width: 640px) {
    .card {
      padding: var(--space-4);
    }
  }
</style>

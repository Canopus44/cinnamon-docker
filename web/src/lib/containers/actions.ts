import type { ContainerAction } from "../api/client";
import {
  containerPause,
  containerRemove,
  containerRestart,
  containerStart,
  containerStop,
  containerUnpause,
  containersAction,
  containersRemove,
  normalizeError,
} from "../api/client";
import type { AppError, BulkFailure, ContainerDto } from "../api/types";
import { SvelteMap } from "svelte/reactivity";
import { resources } from "../stores/resources.svelte";
import { toasts } from "../stores/toasts.svelte";
import { isActiveState } from "./format";

export type ContainerPending = ContainerAction | "remove";

type ActionCopy = {
  gerund: string;
  done: string;
  bulkDone: string;
  failed: string;
  bulkFailed: string;
};

const copy: Record<ContainerPending, ActionCopy> = {
  start: {
    gerund: "Iniciando...",
    done: "Contenedor iniciado",
    bulkDone: "Contenedores iniciados",
    failed: "No se pudo iniciar el contenedor",
    bulkFailed: "No se pudieron iniciar algunos contenedores",
  },
  stop: {
    gerund: "Deteniendo...",
    done: "Contenedor detenido",
    bulkDone: "Contenedores detenidos",
    failed: "No se pudo detener el contenedor",
    bulkFailed: "No se pudieron detener algunos contenedores",
  },
  restart: {
    gerund: "Reiniciando...",
    done: "Contenedor reiniciado",
    bulkDone: "Contenedores reiniciados",
    failed: "No se pudo reiniciar el contenedor",
    bulkFailed: "No se pudieron reiniciar algunos contenedores",
  },
  pause: {
    gerund: "Pausando...",
    done: "Contenedor pausado",
    bulkDone: "Contenedores pausados",
    failed: "No se pudo pausar el contenedor",
    bulkFailed: "No se pudieron pausar algunos contenedores",
  },
  unpause: {
    gerund: "Reanudando...",
    done: "Contenedor reanudado",
    bulkDone: "Contenedores reanudados",
    failed: "No se pudo reanudar el contenedor",
    bulkFailed: "No se pudieron reanudar algunos contenedores",
  },
  remove: {
    gerund: "Eliminando...",
    done: "Contenedor eliminado",
    bulkDone: "Contenedores eliminados",
    failed: "No se pudo eliminar el contenedor",
    bulkFailed: "No se pudieron eliminar algunos contenedores",
  },
};

const pending = new SvelteMap<string, ContainerPending>();

function detail(error: AppError): string {
  return [error.message, error.action].filter((part): part is string => Boolean(part)).join(" ");
}

function pushError(title: string, error: AppError, retry?: () => void): void {
  toasts.push({
    kind: "error",
    title,
    message: detail(error),
    action: retry && error.retryable ? { label: "Reintentar", onclick: retry } : undefined,
  });
}

function pushFailures(title: string, failed: BulkFailure[]): void {
  const first = failed[0];
  if (!first) return;
  const extra = failed.length > 1 ? ` (${failed.length - 1} más)` : "";
  toasts.push({ kind: "error", title, message: `${detail(first.error)}${extra}` });
}

function call(id: string, action: ContainerAction): Promise<void> {
  switch (action) {
    case "start":
      return containerStart(id);
    case "stop":
      return containerStop(id);
    case "restart":
      return containerRestart(id);
    case "pause":
      return containerPause(id);
    case "unpause":
      return containerUnpause(id);
  }
}

async function run(id: string, action: ContainerAction): Promise<void> {
  if (pending.has(id)) return;
  pending.set(id, action);

  try {
    await call(id, action);
    toasts.push({ kind: "success", title: copy[action].done });
  } catch (caught) {
    pushError(copy[action].failed, normalizeError(caught), () => void run(id, action));
  } finally {
    await resources.refresh("containers");
    pending.delete(id);
  }
}

async function runMany(ids: string[], action: ContainerAction): Promise<void> {
  const targets = ids.filter((id) => !pending.has(id));
  if (targets.length === 0) return;

  for (const id of targets) pending.set(id, action);

  try {
    const result = await containersAction(targets, action);
    if (result.failed.length > 0) {
      pushFailures(copy[action].bulkFailed, result.failed);
    } else {
      toasts.push({ kind: "success", title: copy[action].bulkDone });
    }
  } catch (caught) {
    pushError(copy[action].bulkFailed, normalizeError(caught), () => void runMany(targets, action));
  } finally {
    await resources.refresh("containers");
    for (const id of targets) pending.delete(id);
  }
}

async function remove(containers: ContainerDto[], removeVolumes: boolean): Promise<void> {
  const targets = containers.filter((container) => !pending.has(container.id));
  if (targets.length === 0) return;

  const ids = targets.map((container) => container.id);
  const running = targets.filter((container) => isActiveState(container.state)).map((container) => container.id);

  for (const id of ids) pending.set(id, "remove");

  try {
    if (running.length > 0) {
      // Un fallo al detener reaparece en el resultado del borrado.
      await containersAction(running, "stop").catch(() => undefined);
    }

    const result = await containersRemove(ids, removeVolumes);
    if (result.failed.length > 0) {
      pushFailures(copy.remove.bulkFailed, result.failed);
    } else {
      toasts.push({ kind: "success", title: copy.remove.bulkDone });
    }
  } catch (caught) {
    pushError(copy.remove.bulkFailed, normalizeError(caught), () => void remove(targets, removeVolumes));
  } finally {
    await resources.refresh("containers");
    for (const id of ids) pending.delete(id);
  }
}

export function pendingLabel(value: ContainerPending): string {
  return copy[value].gerund;
}

export const containerActions = {
  pendingFor(id: string): ContainerPending | null {
    return pending.get(id) ?? null;
  },
  isPending(id: string): boolean {
    return pending.has(id);
  },
  run,
  runMany,
  remove,
};

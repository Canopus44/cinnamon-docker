import { daemonRetry, daemonStatus, normalizeError } from "../api/client";
import type { AppError, DaemonStatus } from "../api/types";
import { resources } from "./resources.svelte";

let status = $state<DaemonStatus | null>(null);
let loading = $state(false);
let error = $state<AppError | null>(null);
let lastRefresh = 0;
let pending: Promise<void> | null = null;

function apply(next: DaemonStatus) {
  const wasRunning = status?.state === "running";
  status = next;
  error = next.error;
  if (next.state === "running" && !wasRunning) {
    void resources.loadAll();
  }
}

async function run(fetcher: () => Promise<DaemonStatus>): Promise<void> {
  if (pending) return pending;

  loading = true;
  error = null;

  pending = (async () => {
    try {
      const next = await fetcher();
      apply(next);
    } catch (caught) {
      error = normalizeError(caught);
    } finally {
      loading = false;
      lastRefresh = Date.now();
      pending = null;
    }
  })();

  return pending;
}

export const daemon = {
  get status(): DaemonStatus | null {
    return status;
  },
  get loading(): boolean {
    return loading;
  },
  get error(): AppError | null {
    return error;
  },
  get isRunning(): boolean {
    return status?.state === "running";
  },
  get isStopped(): boolean {
    return status?.state === "stopped";
  },
  get hasPermissionError(): boolean {
    return status?.state === "permissionDenied";
  },

  apply,

  refresh(force = false): Promise<void> {
    if (!force && status && Date.now() - lastRefresh < 1000) return Promise.resolve();
    return run(daemonStatus);
  },

  retry(): Promise<void> {
    return run(daemonRetry);
  },
};

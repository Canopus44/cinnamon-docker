import { normalizeError } from "../api/client";
import { statsStart, statsStop } from "../api/streams";
import type { AppError, StatsEvent } from "../api/types";

type Entry = {
  refs: number;
  sessionId: string | null;
  starting: Promise<void> | null;
};

const entries = new Map<string, Entry>();

let samples = $state<Record<string, StatsEvent>>({});
let errors = $state<Record<string, AppError | null>>({});

function removeKey<T>(record: Record<string, T>, key: string): Record<string, T> {
  const next = { ...record };
  delete next[key];
  return next;
}

function streamError(message: string | null): AppError {
  return {
    code: "stream",
    message: message ?? "La sesión de estadísticas terminó con un error",
    detail: null,
    action: null,
    retryable: true,
  };
}

function handleEvent(id: string, event: StatsEvent): void {
  const entry = entries.get(id);
  if (!entry) return;

  if (event.kind === "sample") {
    samples = { ...samples, [id]: event };
    errors = { ...errors, [id]: null };
    return;
  }

  if (event.kind === "error") {
    errors = { ...errors, [id]: streamError(event.message) };
    return;
  }

  if (event.kind === "end") {
    entry.sessionId = null;
    samples = removeKey(samples, id);
    if (entry.refs === 0) {
      entries.delete(id);
      errors = removeKey(errors, id);
    }
  }
}

function start(id: string): void {
  const existing = entries.get(id);
  if (existing) {
    existing.refs += 1;
    return;
  }

  const entry: Entry = { refs: 1, sessionId: null, starting: null };
  entries.set(id, entry);

  entry.starting = (async () => {
    try {
      const sessionId = await statsStart(id, (event) => handleEvent(id, event));
      entry.sessionId = sessionId;
      if (entry.refs === 0) {
        await statsStop(sessionId);
        entries.delete(id);
        samples = removeKey(samples, id);
        errors = removeKey(errors, id);
      }
    } catch (caught) {
      errors = { ...errors, [id]: normalizeError(caught) };
      if (entry.refs === 0) {
        entries.delete(id);
        samples = removeKey(samples, id);
      }
    } finally {
      entry.starting = null;
    }
  })();
}

async function stop(id: string): Promise<void> {
  const entry = entries.get(id);
  if (!entry) return;

  entry.refs = Math.max(0, entry.refs - 1);
  if (entry.refs > 0) return;

  if (entry.starting) {
    await entry.starting;
  }

  if (entry.sessionId) {
    const sessionId = entry.sessionId;
    entry.sessionId = null;
    try {
      await statsStop(sessionId);
    } catch (caught) {
      errors = { ...errors, [id]: normalizeError(caught) };
    }
  }

  entries.delete(id);
  samples = removeKey(samples, id);
  errors = removeKey(errors, id);
}

export const stats = {
  get samples(): Record<string, StatsEvent> {
    return samples;
  },
  get errors(): Record<string, AppError | null> {
    return errors;
  },
  start,
  stop,
  sample(id: string): StatsEvent | null {
    return samples[id] ?? null;
  },
  error(id: string): AppError | null {
    return errors[id] ?? null;
  },
};

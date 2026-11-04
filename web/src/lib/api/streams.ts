import { Channel } from "@tauri-apps/api/core";
import { invokeCommand } from "./client";
import type { LogEvent, PullEvent, StatsEvent, TerminalEvent } from "./types";

export function openChannel<T>(onMessage: (message: T) => void): Channel<T> {
  return new Channel<T>(onMessage);
}

export type LogsOptions = {
  follow?: boolean;
  timestamps?: boolean;
  tail?: number | null;
};

export function logsStart(
  id: string,
  options: LogsOptions,
  onMessage: (event: LogEvent) => void,
): Promise<string> {
  return invokeCommand<string>("logs_start", {
    id,
    follow: options.follow ?? true,
    timestamps: options.timestamps ?? false,
    tail: options.tail ?? 200,
    channel: openChannel(onMessage),
  });
}

export function logsStop(sessionId: string): Promise<void> {
  return invokeCommand<void>("logs_stop", { sessionId });
}

export function statsStart(
  id: string,
  onMessage: (event: StatsEvent) => void,
): Promise<string> {
  return invokeCommand<string>("stats_start", {
    id,
    channel: openChannel(onMessage),
  });
}

export function statsStop(sessionId: string): Promise<void> {
  return invokeCommand<void>("stats_stop", { sessionId });
}

export function terminalOpen(
  id: string,
  shell: string,
  cols: number,
  rows: number,
  onMessage: (event: TerminalEvent) => void,
): Promise<string> {
  return invokeCommand<string>("terminal_open", {
    id,
    shell,
    cols,
    rows,
    channel: openChannel(onMessage),
  });
}

export function terminalInput(sessionId: string, data: string): Promise<void> {
  return invokeCommand<void>("terminal_input", { sessionId, data });
}

export function terminalResize(sessionId: string, cols: number, rows: number): Promise<void> {
  return invokeCommand<void>("terminal_resize", { sessionId, cols, rows });
}

export function terminalClose(sessionId: string): Promise<void> {
  return invokeCommand<void>("terminal_close", { sessionId });
}

export function imagePull(
  reference: string,
  onMessage: (event: PullEvent) => void,
): Promise<string> {
  return invokeCommand<string>("image_pull", {
    reference,
    channel: openChannel(onMessage),
  });
}

export function imagePullCancel(sessionId: string): Promise<void> {
  return invokeCommand<void>("image_pull_cancel", { sessionId });
}

import type { PortDto } from "../api/types";

export type ContainerState =
  | "running"
  | "exited"
  | "paused"
  | "restarting"
  | "created"
  | "dead"
  | "removing";

export type ContainerFilter = "all" | "running" | "stopped";

export type ContainerSortKey = "name" | "state" | "cpu" | "ram" | "created";

const statusRank: Record<ContainerState, number> = {
  running: 0,
  paused: 1,
  restarting: 2,
  exited: 3,
  created: 4,
  dead: 5,
  removing: 6,
};

const containerStates = new Set<string>(Object.keys(statusRank));

export function isContainerState(value: string): value is ContainerState {
  return containerStates.has(value);
}

export function isContainerSortKey(value: string): value is ContainerSortKey {
  return value === "name" || value === "state" || value === "cpu" || value === "ram" || value === "created";
}

export function isActiveState(state: string): boolean {
  return state === "running" || state === "paused" || state === "restarting";
}

export function stateRank(state: string): number {
  return isContainerState(state) ? statusRank[state] : 99;
}

export function shortContainerId(id: string): string {
  return id.slice(0, 12);
}

export function shortImage(image: string): string {
  const withoutDigest = image.split("@")[0] ?? "";
  const slash = withoutDigest.lastIndexOf("/");
  return slash === -1 ? withoutDigest : withoutDigest.slice(slash + 1);
}

export function formatPorts(ports: PortDto[]): string {
  const seen = new Set<string>();
  const parts: string[] = [];

  for (const port of ports) {
    const key = `${port.publicPort ?? ""}|${port.privatePort}|${port.protocol}`;
    if (seen.has(key)) continue;
    seen.add(key);

    const target = `${port.privatePort}/${port.protocol}`;
    parts.push(port.publicPort === null ? target : `${port.publicPort}→${target}`);
  }

  return parts.length > 0 ? parts.join(", ") : "-";
}

export function formatUptime(status: string): string {
  const value = status.trim();
  return value.length > 0 ? value : "-";
}

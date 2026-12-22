export type MountInfo = {
  type: string;
  name: string | null;
  source: string;
  destination: string;
  mode: string;
  readOnly: boolean | null;
};

export type NetworkInfo = {
  name: string;
  ip: string;
  gateway: string;
  mac: string;
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function text(value: unknown): string | null {
  if (typeof value !== "string") return null;
  return value.trim().length > 0 ? value : null;
}

export function restartPolicyLabel(value: unknown): string {
  const raw = text(value);
  if (raw === null) return "Sin política";

  const policy = raw.trim();
  const [name = "", max] = policy.split(":");
  switch (name.toLowerCase()) {
    case "no":
      return "Sin política";
    case "always":
      return "Siempre";
    case "unless-stopped":
      return "Salvo que se detenga";
    case "on-failure":
      return max && /^\d+$/.test(max) ? `Si falla (máximo ${max})` : "Si falla";
    default:
      return policy;
  }
}

export function healthLabel(value: unknown): string {
  const raw = text(value);
  if (raw === null) return "Sin healthcheck";

  switch (raw.trim().toLowerCase()) {
    case "none":
      return "Sin healthcheck";
    case "healthy":
      return "Saludable";
    case "unhealthy":
      return "No saludable";
    case "starting":
      return "Iniciando";
    default:
      return "Sin datos";
  }
}

export function formatMount(value: unknown): MountInfo | null {
  if (!isRecord(value)) return null;

  const type = text(value.Type);
  const source = text(value.Source);
  const destination = text(value.Destination);
  if (type === null && source === null && destination === null) return null;

  const name = text(value.Name);
  const rawMode = text(value.Mode);
  const rw = typeof value.RW === "boolean" ? value.RW : null;
  const mode = rawMode ? rawMode.trim() : rw === null ? "-" : rw ? "rw" : "ro";

  return {
    type: type ? type.trim() : "-",
    name: name ? name.trim() : null,
    source: source ?? "-",
    destination: destination ?? "-",
    mode,
    readOnly: rw === null ? null : !rw,
  };
}

export function mountEntries(inspect: unknown): MountInfo[] {
  if (!isRecord(inspect) || !Array.isArray(inspect.Mounts)) return [];

  const entries: MountInfo[] = [];
  for (const raw of inspect.Mounts) {
    const mount = formatMount(raw);
    if (mount) entries.push(mount);
  }
  return entries;
}

export function networkEntries(inspect: unknown): NetworkInfo[] {
  if (!isRecord(inspect)) return [];
  const settings = inspect.NetworkSettings;
  if (!isRecord(settings)) return [];
  const networks = settings.Networks;
  if (!isRecord(networks)) return [];

  const entries: NetworkInfo[] = [];
  for (const [name, raw] of Object.entries(networks)) {
    if (!name || !isRecord(raw)) continue;
    entries.push({
      name,
      ip: text(raw.IPAddress)?.trim() ?? "-",
      gateway: text(raw.Gateway)?.trim() ?? "-",
      mac: text(raw.MacAddress)?.trim() ?? "-",
    });
  }

  entries.sort((a, b) => a.name.localeCompare(b.name));
  return entries;
}

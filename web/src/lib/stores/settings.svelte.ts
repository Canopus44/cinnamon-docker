export type ThemeMode = "system" | "light" | "dark";
export type MotionMode = "system" | "reduced";
export type TransparencyMode = "system" | "reduced";
export type ContrastMode = "system" | "more";
export type DefaultShell = "auto" | "/bin/bash" | "/bin/sh";
export type LogBufferSize = 10000 | 50000 | 100000;
export type RefreshInterval = 30000 | 60000 | 120000 | 300000;

const keys = {
  theme: "cinnamon-docker.theme",
  motion: "cinnamon-docker.motion",
  transparency: "cinnamon-docker.transparency",
  contrast: "cinnamon-docker.contrast",
  shell: "cinnamon-docker.shell",
  logBuffer: "cinnamon-docker.logBuffer",
  refreshInterval: "cinnamon-docker.refreshInterval",
} as const;

const themes: readonly ThemeMode[] = ["system", "light", "dark"];
const motions: readonly MotionMode[] = ["system", "reduced"];
const transparencies: readonly TransparencyMode[] = ["system", "reduced"];
const contrasts: readonly ContrastMode[] = ["system", "more"];
const shells: readonly DefaultShell[] = ["auto", "/bin/bash", "/bin/sh"];
const logBuffers: readonly LogBufferSize[] = [10000, 50000, 100000];
const refreshIntervals: readonly RefreshInterval[] = [30000, 60000, 120000, 300000];

function readText<T extends string>(
  key: string,
  allowed: readonly T[],
  fallback: T,
): T {
  if (typeof localStorage === "undefined") return fallback;
  try {
    const raw = localStorage.getItem(key);
    return allowed.includes(raw as T) ? (raw as T) : fallback;
  } catch {
    return fallback;
  }
}

function readLogBuffer(): LogBufferSize {
  if (typeof localStorage === "undefined") return 10000;
  try {
    const raw = Number(localStorage.getItem(keys.logBuffer));
    return logBuffers.includes(raw as LogBufferSize) ? (raw as LogBufferSize) : 10000;
  } catch {
    return 10000;
  }
}

function readRefreshInterval(): RefreshInterval {
  if (typeof localStorage === "undefined") return 30000;
  try {
    const raw = Number(localStorage.getItem(keys.refreshInterval));
    return refreshIntervals.includes(raw as RefreshInterval) ? (raw as RefreshInterval) : 30000;
  } catch {
    return 30000;
  }
}

function persist(key: string, value: string | number): void {
  try {
    localStorage.setItem(key, String(value));
  } catch {
    // La preferencia sigue activa en memoria aunque el almacenamiento esté bloqueado.
  }
}

let themeMode = $state<ThemeMode>(readText(keys.theme, themes, "system"));
let motionMode = $state<MotionMode>(readText(keys.motion, motions, "system"));
let transparencyMode = $state<TransparencyMode>(
  readText(keys.transparency, transparencies, "system"),
);
let contrastMode = $state<ContrastMode>(readText(keys.contrast, contrasts, "system"));
let defaultShell = $state<DefaultShell>(readText(keys.shell, shells, "auto"));
let logBuffer = $state<LogBufferSize>(readLogBuffer());
let refreshInterval = $state<RefreshInterval>(readRefreshInterval());

let listening = false;

function matches(query: string): boolean {
  return typeof window !== "undefined" && window.matchMedia(query).matches;
}

function resolvedTheme(): "light" | "dark" {
  if (themeMode !== "system") return themeMode;
  return matches("(prefers-color-scheme: light)") ? "light" : "dark";
}

function resolvedMotion(): "reduced" | "normal" {
  if (motionMode === "reduced") return "reduced";
  return matches("(prefers-reduced-motion: reduce)") ? "reduced" : "normal";
}

function resolvedTransparency(): "reduced" | "normal" {
  if (transparencyMode === "reduced") return "reduced";
  return matches("(prefers-reduced-transparency: reduce)") ? "reduced" : "normal";
}

function resolvedContrast(): "more" | "normal" {
  if (contrastMode === "more") return "more";
  return matches("(prefers-contrast: more)") ? "more" : "normal";
}

function applyAttributes(): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  root.dataset.theme = resolvedTheme();
  root.dataset.motion = resolvedMotion();
  root.dataset.transparency = resolvedTransparency();
  root.dataset.contrast = resolvedContrast();
}

function watchMedia(): void {
  if (listening || typeof window === "undefined") return;
  listening = true;

  const queries = [
    "(prefers-color-scheme: light)",
    "(prefers-reduced-motion: reduce)",
    "(prefers-reduced-transparency: reduce)",
    "(prefers-contrast: more)",
  ];

  for (const query of queries) {
    const media = window.matchMedia(query);
    const update = () => applyAttributes();
    media.addEventListener("change", update);
  }
}

function withThemeTransition(change: () => void): void {
  if (typeof document === "undefined") {
    change();
    return;
  }

  if (resolvedMotion() === "reduced") {
    change();
    return;
  }

  // WebKitGTK 2.54 aborta con View Transitions al cambiar tema; se usa la transición CSS.
  const root = document.documentElement;
  root.classList.add("theme-transition");
  change();
  window.setTimeout(() => root.classList.remove("theme-transition"), 200);
}

export const settings = {
  get themeMode(): ThemeMode {
    return themeMode;
  },
  get motionMode(): MotionMode {
    return motionMode;
  },
  get transparencyMode(): TransparencyMode {
    return transparencyMode;
  },
  get contrastMode(): ContrastMode {
    return contrastMode;
  },
  get defaultShell(): DefaultShell {
    return defaultShell;
  },
  get logBuffer(): LogBufferSize {
    return logBuffer;
  },
  get refreshInterval(): RefreshInterval {
    return refreshInterval;
  },

  apply(): void {
    watchMedia();
    applyAttributes();
  },

  setThemeMode(mode: ThemeMode): void {
    themeMode = mode;
    persist(keys.theme, mode);
    withThemeTransition(applyAttributes);
  },

  setMotionMode(mode: MotionMode): void {
    motionMode = mode;
    persist(keys.motion, mode);
    applyAttributes();
  },

  setTransparencyMode(mode: TransparencyMode): void {
    transparencyMode = mode;
    persist(keys.transparency, mode);
    applyAttributes();
  },

  setContrastMode(mode: ContrastMode): void {
    contrastMode = mode;
    persist(keys.contrast, mode);
    applyAttributes();
  },

  setDefaultShell(shell: DefaultShell): void {
    defaultShell = shell;
    persist(keys.shell, shell);
  },

  setLogBuffer(size: LogBufferSize): void {
    logBuffer = size;
    persist(keys.logBuffer, size);
  },

  setRefreshInterval(value: RefreshInterval): void {
    if (!refreshIntervals.includes(value)) return;
    refreshInterval = value;
    persist(keys.refreshInterval, value);
  },
};

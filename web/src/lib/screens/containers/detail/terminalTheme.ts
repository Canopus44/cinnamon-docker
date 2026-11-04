import type { ITheme } from "@xterm/xterm";

/*
 * xterm no acepta variables CSS en su tema, así que se leen una vez al crear
 * cada terminal. Los valores de reserva solo cubren el caso sin documento
 * (SSR o pruebas): coinciden con los tokens del tema oscuro.
 */
function readVar(name: string, fallback: string): string {
  if (typeof document === "undefined") return fallback;
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return value || fallback;
}

function cssPixels(value: string, fallback: number): number {
  const match = /^([\d.]+)(px|rem|em)$/.exec(value.trim());
  if (!match) return fallback;

  const amount = Number(match[1] ?? "");
  const unit = match[2] ?? "";
  if (!Number.isFinite(amount) || amount <= 0) return fallback;
  if (unit === "px") return amount;

  const rootSize =
    typeof document === "undefined"
      ? 16
      : Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
  return amount * rootSize;
}

export function terminalTheme(): ITheme {
  return {
    foreground: readVar("--color-text", "#f2f4f7"),
    background: readVar("--color-surface-1", "#151a21"),
    cursor: readVar("--color-accent", "#1d63ed"),
    cursorAccent: readVar("--color-on-accent", "#ffffff"),
    selectionBackground: readVar("--color-accent-soft", "rgba(29, 99, 237, 0.32)"),
    selectionInactiveBackground: readVar("--color-selected-bg", "rgba(29, 99, 237, 0.16)"),
    scrollbarSliderBackground: readVar("--color-scrollbar-thumb", "rgba(255, 255, 255, 0.14)"),
    scrollbarSliderHoverBackground: readVar(
      "--color-scrollbar-thumb-hover",
      "rgba(255, 255, 255, 0.24)",
    ),
    /* Los tokens no tienen paleta ANSI propia; se reutilizan los semánticos. */
    black: readVar("--color-text-disabled", "#6b7686"),
    brightBlack: readVar("--color-text-subtle", "#808b9c"),
    red: readVar("--color-danger-ink", "#f97066"),
    brightRed: readVar("--color-danger", "#f04438"),
    green: readVar("--color-running-ink", "#2fb36d"),
    brightGreen: readVar("--color-running", "#2fb36d"),
    yellow: readVar("--color-warning-ink", "#f5a524"),
    brightYellow: readVar("--color-warning", "#f5a524"),
    blue: readVar("--color-info-ink", "#6b9bff"),
    brightBlue: readVar("--color-info", "#1d63ed"),
    magenta: readVar("--color-danger-ink", "#f97066"),
    brightMagenta: readVar("--color-danger", "#f04438"),
    cyan: readVar("--color-info-ink", "#6b9bff"),
    brightCyan: readVar("--color-info", "#1d63ed"),
    white: readVar("--color-text-muted", "#9aa4b2"),
    brightWhite: readVar("--color-text", "#f2f4f7"),
  };
}

export function terminalFont(): { fontFamily: string; fontSize: number } {
  return {
    fontFamily: readVar("--font-mono", 'ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace'),
    fontSize: cssPixels(readVar("--text-sm", "0.75rem"), 12),
  };
}

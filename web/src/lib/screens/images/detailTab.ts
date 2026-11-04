export type ImageDetailTab = "inspect" | "history";

let pending: { id: string; tab: ImageDetailTab } | null = null;

/** El router de imágenes no admite pestaña en la URL; se pasa de forma transitoria. */
export function requestImageTab(id: string, tab: ImageDetailTab): void {
  pending = { id, tab };
}

export function takeImageTab(id: string): ImageDetailTab | null {
  if (!pending || pending.id !== id) return null;
  const tab = pending.tab;
  pending = null;
  return tab;
}

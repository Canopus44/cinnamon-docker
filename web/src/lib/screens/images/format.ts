import type { ImageDto } from "../../api/types";
import { formatBytes, formatDate } from "../../utils/format";

export const untaggedLabel = "<sin etiqueta>";

const emptyTag = "<none>:<none>";

export function imageTags(image: Pick<ImageDto, "tags">): string[] {
  return image.tags.filter((tag) => tag.length > 0 && tag !== emptyTag);
}

export function imageReference(image: Pick<ImageDto, "tags">): string {
  return imageTags(image)[0] ?? untaggedLabel;
}

export function pullReference(image: Pick<ImageDto, "tags">): string | null {
  return imageTags(image)[0] ?? null;
}

/** Referencia para crear contenedores: la etiqueta o, si no hay, el ID. */
export function imageTarget(image: Pick<ImageDto, "id" | "tags">): string {
  return imageTags(image)[0] ?? image.id;
}

export function shortImageId(id: string, length = 12): string {
  const bare = id.replace(/^sha256:/, "");
  return bare.length > length ? bare.slice(0, length) : bare;
}

export function formatImageCreated(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds <= 0) return "Fecha no válida";
  return formatDate(seconds * 1000);
}

export function formatImageSize(bytes: number): string {
  return formatBytes(bytes);
}

import { toasts } from "../../stores/toasts.svelte";

async function write(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    const copied = document.execCommand("copy");
    area.remove();
    return copied;
  }
}

export async function copyText(text: string, title: string): Promise<void> {
  const copied = await write(text);
  toasts.push(
    copied
      ? { kind: "success", title }
      : { kind: "error", title: "No se pudo copiar al portapapeles" },
  );
}

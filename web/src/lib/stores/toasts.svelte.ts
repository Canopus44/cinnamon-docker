import { shortId } from "../utils/id";

export type ToastKind = "success" | "warning" | "error" | "info";

export type ToastAction = {
  label: string;
  onclick: () => void;
};

export type ToastInput = {
  kind: ToastKind;
  title: string;
  message?: string;
  action?: ToastAction;
  duration?: number | null;
};

export type ToastItem = ToastInput & {
  id: string;
  duration: number | null;
};

const durations: Record<ToastKind, number | null> = {
  success: 4000,
  warning: 6000,
  error: null,
  info: 6000,
};

const maxToasts = 3;

let items = $state<ToastItem[]>([]);

export const toasts = {
  get items(): ToastItem[] {
    return items;
  },

  push(input: ToastInput): string {
    const duration = input.duration === undefined ? durations[input.kind] : input.duration;
    const toast: ToastItem = { ...input, id: shortId(8), duration };
    items = [...items, toast].slice(-maxToasts);
    return toast.id;
  },

  dismiss(id: string): void {
    items = items.filter((toast) => toast.id !== id);
  },

  clear(): void {
    items = [];
  },
};

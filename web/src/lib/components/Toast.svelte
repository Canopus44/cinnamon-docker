<script lang="ts">
  import { CircleCheck, CircleX, Info, TriangleAlert, X } from "lucide-svelte";
  import { onMount } from "svelte";
  import { animateOpen, prefersReducedMotion } from "../motion/spring";
  import type { ToastItem } from "../stores/toasts.svelte";
  import IconButton from "./IconButton.svelte";

  const icons = {
    success: CircleCheck,
    warning: TriangleAlert,
    error: CircleX,
    info: Info,
  } as const;

  type Props = {
    toast: ToastItem;
    ondismiss: () => void;
  };

  let { toast, ondismiss }: Props = $props();

  let element = $state<HTMLDivElement | null>(null);
  let timer: ReturnType<typeof setTimeout> | null = null;
  let entering: ReturnType<typeof animateOpen> | null = null;
  let closing = false;

  const Icon = $derived(icons[toast.kind]);
  const ink = $derived(
    toast.kind === "success"
      ? "var(--color-running-ink)"
      : toast.kind === "warning"
        ? "var(--color-warning-ink)"
        : toast.kind === "error"
          ? "var(--color-danger-ink)"
          : "var(--color-info-ink)",
  );

  function clearTimer() {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  }

  async function requestClose() {
    if (closing) return;
    closing = true;
    clearTimer();
    entering?.cancel();

    if (element) {
      const controls = animateOpen(element, {
        from: { opacity: 1, transform: "translateY(0) scale(1)" },
        to: { opacity: 0, transform: "translateY(4px) scale(0.98)" },
        reducedMotion: prefersReducedMotion(),
      });
      await Promise.race([
        controls.finished,
        new Promise<void>((resolve) => setTimeout(resolve, 400)),
      ]);
    }

    ondismiss();
  }

  function runAction() {
    toast.action?.onclick();
    void requestClose();
  }

  onMount(() => {
    if (element) {
      entering = animateOpen(element);
    }

    if (toast.duration !== null) {
      timer = setTimeout(() => {
        void requestClose();
      }, toast.duration);
    }

    return () => {
      clearTimer();
      entering?.cancel();
    };
  });
</script>

<div
  class="toast toast--{toast.kind}"
  style:--toast-ink={ink}
  role={toast.kind === "error" ? "alert" : "status"}
  aria-live={toast.kind === "error" ? "assertive" : "polite"}
  aria-atomic="true"
  bind:this={element}
>
  <Icon class="icon icon--sm toast__icon" aria-hidden="true" />

  <div class="toast__body">
    <p class="toast__title">{toast.title}</p>
    {#if toast.message}
      <p class="toast__message">{toast.message}</p>
    {/if}
    {#if toast.action}
      <button type="button" class="toast__action" onclick={runAction}>
        {toast.action.label}
      </button>
    {/if}
  </div>

  <IconButton label="Cerrar notificación" title="Cerrar notificación" onclick={() => void requestClose()}>
    <X class="icon icon--sm" aria-hidden="true" />
  </IconButton>
</div>

<style>
  .toast {
    display: flex;
    align-items: flex-start;
    gap: var(--control-gap);
    width: 100%;
    padding: var(--toast-padding);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
    box-shadow: var(--shadow-2);
    pointer-events: auto;
  }

  .toast__icon {
    margin-top: var(--space-1);
    color: var(--toast-ink, var(--color-text-muted));
  }

  .toast__body {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    flex: 1;
    min-width: 0;
  }

  .toast__title {
    font-size: var(--text-sm);
    font-weight: var(--weight-semibold);
    line-height: var(--leading-sm);
  }

  .toast__message {
    color: var(--color-text-muted);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .toast__action {
    align-self: flex-start;
    margin-top: var(--space-1);
    color: var(--color-accent);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .toast__action:hover {
    color: var(--color-accent-hover);
    text-decoration: underline;
  }
</style>

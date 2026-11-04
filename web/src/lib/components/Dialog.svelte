<script lang="ts">
  import { X } from "lucide-svelte";
  import type { Snippet } from "svelte";
  import { animateOpen, prefersReducedMotion } from "../motion/spring";
  import IconButton from "./IconButton.svelte";

  type Props = {
    open?: boolean;
    title: string;
    description?: string;
    children?: Snippet;
    actions?: Snippet;
    busy?: boolean;
    closeOnBackdrop?: boolean;
    onclose?: () => void;
  };

  let {
    open = $bindable(false),
    title,
    description,
    children,
    actions,
    busy = false,
    closeOnBackdrop = true,
    onclose,
  }: Props = $props();

  const uid = $props.id();
  const titleId = `dialog-${uid}-title`;
  const descriptionId = `dialog-${uid}-description`;

  let dialogEl = $state<HTMLDialogElement | null>(null);
  let panelEl = $state<HTMLDivElement | null>(null);
  let closing = false;
  let entry: ReturnType<typeof animateOpen> | null = null;

  function requestClose() {
    if (busy) return;
    open = false;
  }

  function onCancel(event: Event) {
    event.preventDefault();
    requestClose();
  }

  function onBackdrop(event: MouseEvent) {
    if (!closeOnBackdrop || event.target !== dialogEl) return;
    requestClose();
  }

  async function closeAnimated() {
    const element = dialogEl;
    if (!element || closing) return;
    closing = true;
    entry?.cancel();

    if (panelEl) {
      const controls = animateOpen(panelEl, {
        from: { opacity: 1, transform: "translateY(0) scale(1)" },
        to: { opacity: 0, transform: "translateY(4px) scale(0.98)" },
        reducedMotion: prefersReducedMotion(),
      });
      await Promise.race([
        controls.finished,
        new Promise<void>((resolve) => setTimeout(resolve, 400)),
      ]);
    }

    element.close();
    closing = false;
  }

  $effect(() => {
    const element = dialogEl;
    if (!element) return;

    if (open && !element.open) {
      element.showModal();
      if (panelEl) {
        entry = animateOpen(panelEl);
      }
    } else if (!open && element.open && !closing) {
      void closeAnimated();
    }
  });

  $effect(() => {
    const element = dialogEl;
    if (!element) return;

    const handleClose = () => {
      if (open) open = false;
      onclose?.();
    };

    element.addEventListener("close", handleClose);
    return () => element.removeEventListener("close", handleClose);
  });
</script>

<dialog
  class="dialog"
  bind:this={dialogEl}
  aria-labelledby={titleId}
  aria-describedby={description ? descriptionId : undefined}
  aria-busy={busy ? "true" : undefined}
  oncancel={onCancel}
  onclick={onBackdrop}
>
  <div class="dialog__panel" bind:this={panelEl}>
    <header class="dialog__header">
      <div class="dialog__heading">
        <h2 class="dialog__title" id={titleId}>{title}</h2>
        {#if description}
          <p class="dialog__description" id={descriptionId}>{description}</p>
        {/if}
      </div>

      <IconButton label="Cerrar" title="Cerrar" disabled={busy} onclick={requestClose}>
        <X class="icon icon--sm" aria-hidden="true" />
      </IconButton>
    </header>

    {#if children}
      <div class="dialog__body">{@render children()}</div>
    {/if}

    {#if actions}
      <footer class="dialog__actions">{@render actions()}</footer>
    {/if}
  </div>
</dialog>

<style>
  .dialog {
    position: fixed;
    inset: 0;
    width: min(var(--dialog-max-width), calc(100vw - var(--space-8)));
    max-height: calc(100dvh - var(--space-8));
    margin: auto;
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-text);
  }

  .dialog::backdrop {
    background: var(--color-backdrop);
  }

  .dialog__panel {
    display: flex;
    flex-direction: column;
    max-height: calc(100dvh - var(--space-8));
    overflow: hidden;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-lg);
    background: var(--color-surface-1);
    box-shadow: var(--shadow-3);
  }

  .dialog__header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--dialog-gap);
    padding: var(--dialog-padding);
  }

  .dialog__heading {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .dialog__title {
    font-size: var(--text-lg);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
    line-height: var(--leading-lg);
  }

  .dialog__description {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .dialog__body {
    min-height: 0;
    padding: 0 var(--dialog-padding) var(--dialog-padding);
    overflow: auto;
  }

  .dialog__actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--control-gap);
    padding: var(--dialog-padding);
    border-top: var(--border-width) solid var(--color-border);
  }
</style>

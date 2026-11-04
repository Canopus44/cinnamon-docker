<script lang="ts">
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  type Props = {
    open?: boolean;
    title: string;
    message: string;
    confirmLabel?: string;
    cancelLabel?: string;
    destructive?: boolean;
    busy?: boolean;
    onconfirm?: () => void;
    oncancel?: () => void;
    onclose?: () => void;
  };

  let {
    open = $bindable(false),
    title,
    message,
    confirmLabel = "Confirmar",
    cancelLabel = "Cancelar",
    destructive = true,
    busy = false,
    onconfirm,
    oncancel,
    onclose,
  }: Props = $props();

  function cancel() {
    open = false;
    oncancel?.();
  }

  function confirm() {
    onconfirm?.();
  }
</script>

<Dialog {title} {busy} bind:open {onclose} description={message}>
  {#snippet actions()}
    <Button variant="secondary" onclick={cancel} disabled={busy}>{cancelLabel}</Button>
    <Button
      variant={destructive ? "danger" : "primary"}
      onclick={confirm}
      loading={busy}
    >{confirmLabel}</Button>
  {/snippet}
</Dialog>

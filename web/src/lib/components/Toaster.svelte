<script lang="ts">
  import { toasts } from "../stores/toasts.svelte";
  import Toast from "./Toast.svelte";
</script>

<div class="toaster">
  {#each toasts.items as toast (toast.id)}
    <Toast {toast} ondismiss={() => toasts.dismiss(toast.id)} />
  {/each}
</div>

<style>
  .toaster {
    position: fixed;
    right: var(--space-4);
    bottom: var(--space-4);
    z-index: var(--z-toast);
    display: flex;
    flex-direction: column;
    gap: var(--toast-gap);
    width: var(--toast-width);
    max-width: calc(100vw - var(--space-8));
    pointer-events: none;
  }
</style>

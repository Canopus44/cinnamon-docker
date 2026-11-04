<script lang="ts">
  import { Search, X } from "lucide-svelte";
  import IconButton from "./IconButton.svelte";
  import TextField from "./TextField.svelte";

  type Props = {
    value?: string;
    label?: string;
    placeholder?: string;
    disabled?: boolean;
    id?: string;
    oninput?: (value: string) => void;
  };

  let {
    value = $bindable(""),
    label = "Buscar",
    placeholder = "Buscar",
    disabled = false,
    id,
    oninput,
  }: Props = $props();

  function clear() {
    value = "";
    oninput?.("");
  }
</script>

<TextField
  bind:value
  {label}
  {placeholder}
  {disabled}
  {id}
  hideLabel
  ariaLabel={label}
  type="search"
  oninput={(next) => oninput?.(next)}
>
  {#snippet leading()}
    <Search class="icon icon--sm" aria-hidden="true" />
  {/snippet}

  {#snippet trailing()}
    {#if value}
      <IconButton label="Limpiar búsqueda" title="Limpiar búsqueda" {disabled} onclick={clear}>
        <X class="icon icon--sm" aria-hidden="true" />
      </IconButton>
    {/if}
  {/snippet}
</TextField>

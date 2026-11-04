<script lang="ts">
  import { Plus, Trash2 } from "lucide-svelte";
  import Button from "../../components/Button.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import TextField from "../../components/TextField.svelte";

  export type KeyValueEntry = {
    key: string;
    value: string;
  };

  type Props = {
    entries?: KeyValueEntry[];
    legend?: string;
    keyLabel?: string;
    valueLabel?: string;
    keyPlaceholder?: string;
    valuePlaceholder?: string;
    addLabel?: string;
    removeLabel?: string;
    hint?: string;
    errors?: (string | undefined)[];
    disabled?: boolean;
  };

  let {
    entries = $bindable([]),
    legend = "Pares clave/valor",
    keyLabel = "Clave",
    valueLabel = "Valor",
    keyPlaceholder = "",
    valuePlaceholder = "",
    addLabel = "Añadir par",
    removeLabel = "Quitar par",
    hint,
    errors = [],
    disabled = false,
  }: Props = $props();

  function add(): void {
    entries = [...entries, { key: "", value: "" }];
  }

  function remove(index: number): void {
    entries = entries.filter((_, position) => position !== index);
  }
</script>

<fieldset class="kv" {disabled}>
  <legend class="kv__legend">{legend}</legend>

  {#each entries as entry, index (index)}
    <div class="kv__row">
      <TextField
        label={keyLabel}
        ariaLabel={`${keyLabel} ${index + 1}`}
        bind:value={entry.key}
        placeholder={keyPlaceholder}
        error={errors[index]}
        mono
        {disabled}
      />
      <TextField
        label={valueLabel}
        ariaLabel={`${valueLabel} ${index + 1}`}
        bind:value={entry.value}
        placeholder={valuePlaceholder}
        mono
        {disabled}
      />
      <span class="kv__remove">
        <IconButton
          label={removeLabel}
          title={removeLabel}
          {disabled}
          onclick={() => remove(index)}
        >
          <Trash2 class="icon icon--sm" aria-hidden="true" />
        </IconButton>
      </span>
    </div>
  {/each}

  <div>
    <Button size="sm" variant="secondary" {disabled} onclick={add}>
      {#snippet icon()}
        <Plus class="icon icon--sm" aria-hidden="true" />
      {/snippet}
      {addLabel}
    </Button>
  </div>

  {#if hint}
    <p class="kv__hint">{hint}</p>
  {/if}
</fieldset>

<style>
  .kv {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .kv__legend {
    padding: 0;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .kv__row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--control-gap);
    min-width: 0;
  }

  .kv__remove {
    margin-top: calc(var(--text-sm) * var(--leading-sm) + var(--field-gap));
  }

  .kv__hint {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }
</style>

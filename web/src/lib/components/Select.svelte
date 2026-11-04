<script lang="ts">
  import { ChevronDown } from "lucide-svelte";

  export type SelectOption = {
    value: string;
    label: string;
    disabled?: boolean;
  };

  type Props = {
    label: string;
    options: SelectOption[];
    value?: string;
    hint?: string;
    error?: string;
    required?: boolean;
    disabled?: boolean;
    id?: string;
    onchange?: (value: string) => void;
  };

  let {
    label,
    options,
    value = $bindable(""),
    hint,
    error,
    required = false,
    disabled = false,
    id,
    onchange,
  }: Props = $props();

  const uid = $props.id();
  const fieldId = $derived(id ?? `select-${uid}`);
  const hintId = $derived(`${fieldId}-hint`);
  const errorId = $derived(`${fieldId}-error`);

  const describedBy = $derived(
    [hint ? hintId : null, error ? errorId : null].filter(Boolean).join(" ") || undefined,
  );

  function handleChange(event: Event) {
    value = (event.currentTarget as HTMLSelectElement).value;
    onchange?.(value);
  }
</script>

<div class="field" class:field--error={Boolean(error)} class:field--disabled={disabled}>
  <label class="field__label" for={fieldId}>
    {label}
    {#if required}<span class="field__required" aria-hidden="true">*</span>{/if}
  </label>

  <div class="field__control">
    <select
      class="field__select"
      id={fieldId}
      {value}
      {disabled}
      required={required}
      aria-invalid={error ? "true" : undefined}
      aria-describedby={describedBy}
      onchange={handleChange}
    >
      {#each options as option}
        <option value={option.value} disabled={option.disabled}>{option.label}</option>
      {/each}
    </select>
    <span class="field__chevron" aria-hidden="true">
      <ChevronDown class="icon icon--sm" />
    </span>
  </div>

  {#if hint}
    <p class="field__hint" id={hintId}>{hint}</p>
  {/if}

  {#if error}
    <p class="field__error" id={errorId}>{error}</p>
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--field-gap);
    min-width: 0;
  }

  .field__label {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    line-height: var(--leading-sm);
  }

  .field__required {
    color: var(--color-danger-ink);
  }

  .field__control {
    position: relative;
    display: flex;
    align-items: center;
    height: var(--control-height-md);
    border: var(--border-width) solid var(--color-field-border);
    border-radius: var(--radius-sm);
    background: var(--color-field-bg);
    transition:
      border-color var(--duration-fast) var(--ease-standard),
      box-shadow var(--duration-fast) var(--ease-standard);
  }

  .field__control:hover {
    border-color: var(--color-field-border-hover);
  }

  .field__control:focus-within {
    border-color: var(--color-accent);
    box-shadow: var(--shadow-focus);
  }

  .field__select {
    width: 100%;
    height: 100%;
    padding: 0 var(--select-chevron-space) 0 var(--control-padding-x-md);
    border: 0;
    background: none;
    color: var(--color-text);
    font-size: var(--text-base);
    appearance: none;
    outline: none;
    cursor: pointer;
  }

  .field__select:disabled {
    cursor: not-allowed;
  }

  .field__chevron {
    position: absolute;
    right: var(--control-padding-x-sm);
    color: var(--color-text-subtle);
    pointer-events: none;
  }

  .field__hint,
  .field__error {
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .field__hint {
    color: var(--color-text-subtle);
  }

  .field__error {
    color: var(--color-danger-ink);
  }

  .field--error .field__control {
    border-color: var(--color-invalid-border);
  }

  .field--error .field__control:focus-within {
    border-color: var(--color-invalid-border);
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-danger-soft);
  }

  .field--disabled {
    opacity: var(--opacity-disabled);
  }
</style>

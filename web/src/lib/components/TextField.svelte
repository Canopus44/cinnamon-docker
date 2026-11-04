<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import type { Snippet } from "svelte";

  type Props = {
    label: string;
    value?: string;
    hint?: string;
    error?: string;
    required?: boolean;
    disabled?: boolean;
    mono?: boolean;
    autocomplete?: HTMLInputAttributes["autocomplete"];
    placeholder?: string;
    type?: "text" | "search" | "password" | "email" | "url";
    id?: string;
    hideLabel?: boolean;
    leading?: Snippet;
    trailing?: Snippet;
    ariaLabel?: string;
    oninput?: (value: string, event: Event) => void;
  };

  let {
    label,
    value = $bindable(""),
    hint,
    error,
    required = false,
    disabled = false,
    mono = false,
    autocomplete = "off",
    placeholder,
    type = "text",
    id,
    hideLabel = false,
    leading,
    trailing,
    ariaLabel,
    oninput,
  }: Props = $props();

  const uid = $props.id();
  const fieldId = $derived(id ?? `field-${uid}`);
  const hintId = $derived(`${fieldId}-hint`);
  const errorId = $derived(`${fieldId}-error`);

  const describedBy = $derived(
    [hint ? hintId : null, error ? errorId : null].filter(Boolean).join(" ") || undefined,
  );

  function handleInput(event: Event) {
    const target = event.currentTarget as HTMLInputElement;
    value = target.value;
    oninput?.(target.value, event);
  }
</script>

<div class="field" class:field--error={Boolean(error)} class:field--disabled={disabled}>
  <label class:sr-only={hideLabel} class="field__label" for={fieldId}>
    {label}
    {#if required}<span class="field__required" aria-hidden="true">*</span>{/if}
  </label>

  <div class="field__control">
    {#if leading}
      <span class="field__affix" aria-hidden="true">{@render leading()}</span>
    {/if}

    <input
      class="field__input"
      class:mono
      id={fieldId}
      {type}
      {value}
      {placeholder}
      {disabled}
      {autocomplete}
      required={required}
      aria-label={ariaLabel}
      aria-invalid={error ? "true" : undefined}
      aria-describedby={describedBy}
      oninput={handleInput}
    />

    {#if trailing}
      <span class="field__affix">{@render trailing()}</span>
    {/if}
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
    display: flex;
    align-items: center;
    gap: var(--control-gap-tight);
    height: var(--control-height-md);
    padding: 0 var(--control-padding-x-md);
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

  .field__input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    background: none;
    color: var(--color-text);
    font-size: var(--text-base);
    outline: none;
  }

  .field__input::placeholder {
    color: var(--color-text-subtle);
  }

  /* Oculta la cruz nativa de input[type="search"]: el componente ya trae la suya. */
  .field__input::-webkit-search-cancel-button,
  .field__input::-webkit-search-decoration {
    appearance: none;
  }

  .field__affix {
    display: inline-flex;
    align-items: center;
    color: var(--color-text-subtle);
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

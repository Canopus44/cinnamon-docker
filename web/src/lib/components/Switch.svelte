<script lang="ts">
  type Props = {
    label: string;
    description?: string;
    checked?: boolean;
    disabled?: boolean;
    id?: string;
    onchange?: (checked: boolean) => void;
  };

  let {
    label,
    description,
    checked = $bindable(false),
    disabled = false,
    id,
    onchange,
  }: Props = $props();

  const uid = $props.id();
  const fieldId = $derived(id ?? `switch-${uid}`);
  const descriptionId = $derived(`${fieldId}-description`);

  function handleChange(event: Event) {
    checked = (event.currentTarget as HTMLInputElement).checked;
    onchange?.(checked);
  }
</script>

<label class="switch" class:switch--disabled={disabled} for={fieldId}>
  <input
    class="switch__input"
    id={fieldId}
    type="checkbox"
    role="switch"
    {checked}
    {disabled}
    aria-checked={checked ? "true" : "false"}
    aria-describedby={description ? descriptionId : undefined}
    onchange={handleChange}
  />
  <span class="switch__track" aria-hidden="true">
    <span class="switch__thumb"></span>
  </span>
  <span class="switch__text">
    <span class="switch__label">{label}</span>
    {#if description}
      <span class="switch__description" id={descriptionId}>{description}</span>
    {/if}
  </span>
</label>

<style>
  .switch {
    display: flex;
    align-items: flex-start;
    gap: var(--control-gap);
    cursor: pointer;
  }

  .switch__input {
    position: absolute;
    width: var(--visually-hidden-size);
    height: var(--visually-hidden-size);
    margin: 0;
    opacity: 0;
  }

  .switch__track {
    position: relative;
    flex: none;
    width: var(--switch-width);
    height: var(--switch-height);
    margin-top: var(--space-1);
    border: var(--border-width) solid var(--color-border-strong);
    border-radius: var(--radius-full);
    background: var(--color-surface-2);
    transition:
      background-color var(--duration-fast) var(--ease-standard),
      border-color var(--duration-fast) var(--ease-standard);
  }

  .switch__thumb {
    position: absolute;
    top: var(--switch-padding);
    left: var(--switch-padding);
    width: var(--switch-thumb-size);
    height: var(--switch-thumb-size);
    border-radius: var(--radius-full);
    background: var(--color-text-muted);
    transition:
      transform var(--duration-fast) var(--ease-standard),
      background-color var(--duration-fast) var(--ease-standard);
  }

  .switch__input:checked + .switch__track {
    border-color: var(--color-accent);
    background: var(--color-accent);
  }

  .switch__input:checked + .switch__track .switch__thumb {
    background: var(--color-on-accent);
    transform: translateX(calc(var(--switch-width) - var(--switch-thumb-size) - var(--switch-padding) * 2 - var(--border-width) * 2));
  }

  .switch__input:focus-visible + .switch__track {
    outline: var(--focus-ring-width) solid var(--focus-ring-color);
    outline-offset: var(--focus-ring-offset);
  }

  .switch__text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .switch__label {
    color: var(--color-text);
    font-size: var(--text-base);
    line-height: var(--leading-base);
  }

  .switch__description {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .switch--disabled {
    opacity: var(--opacity-disabled);
    cursor: not-allowed;
  }
</style>

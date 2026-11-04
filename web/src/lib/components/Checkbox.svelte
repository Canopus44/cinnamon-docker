<script lang="ts">
  type Props = {
    label: string;
    description?: string;
    checked?: boolean;
    disabled?: boolean;
    id?: string;
  };

  let { label, description, checked = $bindable(false), disabled = false, id }: Props = $props();

  const uid = $props.id();
  const fieldId = $derived(id ?? `checkbox-${uid}`);
  const descriptionId = $derived(`${fieldId}-description`);
</script>

<label class="checkbox" class:checkbox--disabled={disabled} for={fieldId}>
  <input
    class="checkbox__input"
    id={fieldId}
    type="checkbox"
    bind:checked
    {disabled}
    aria-describedby={description ? descriptionId : undefined}
  />
  <span class="checkbox__text">
    <span class="checkbox__label">{label}</span>
    {#if description}
      <span class="checkbox__description" id={descriptionId}>{description}</span>
    {/if}
  </span>
</label>

<style>
  .checkbox {
    display: flex;
    align-items: flex-start;
    gap: var(--control-gap);
    cursor: pointer;
  }

  .checkbox__input {
    flex: none;
    width: var(--icon-size-md);
    height: var(--icon-size-md);
    margin-top: var(--space-1);
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .checkbox__text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .checkbox__label {
    color: var(--color-text);
    font-size: var(--text-base);
    line-height: var(--leading-base);
  }

  .checkbox__description {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
    line-height: var(--leading-xs);
  }

  .checkbox--disabled {
    opacity: var(--opacity-disabled);
    cursor: not-allowed;
  }

  .checkbox--disabled .checkbox__input {
    cursor: not-allowed;
  }
</style>

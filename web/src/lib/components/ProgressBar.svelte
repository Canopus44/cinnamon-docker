<script lang="ts">
  import { formatPercent } from "../utils/format";

  type Props = {
    value?: number;
    max?: number;
    label?: string;
    ariaLabel?: string;
  };

  let { value, max = 100, label, ariaLabel }: Props = $props();

  const uid = $props.id();
  const labelId = `progress-${uid}-label`;
  const indeterminate = $derived(value === undefined);
  const clamped = $derived(Math.max(0, Math.min(value ?? 0, max)));
  const percent = $derived(max > 0 ? (clamped / max) * 100 : 0);
</script>

<div
  class="progress"
  role="progressbar"
  aria-labelledby={label ? labelId : undefined}
  aria-label={label ? undefined : ariaLabel}
  aria-valuemin={0}
  aria-valuemax={max}
  aria-valuenow={indeterminate ? undefined : clamped}
  aria-valuetext={indeterminate ? "Cargando" : undefined}
>
  {#if label}
    <div class="progress__header">
      <span class="progress__label" id={labelId}>{label}</span>
      <span class="progress__value num">{formatPercent(percent)}</span>
    </div>
  {/if}

  <div class="progress__track">
    <div
      class="progress__fill"
      class:progress__fill--indeterminate={indeterminate}
      style:width={indeterminate ? undefined : `${percent}%`}
    ></div>
  </div>
</div>

<style>
  .progress {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }

  .progress__header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .progress__label {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .progress__value {
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .progress__track {
    position: relative;
    height: var(--progress-height);
    overflow: hidden;
    border-radius: var(--radius-full);
    background: var(--progress-track);
  }

  .progress__fill {
    height: 100%;
    border-radius: var(--radius-full);
    background: var(--progress-fill);
    transition: width var(--duration-base) var(--ease-standard);
  }

  .progress__fill--indeterminate {
    width: 35%;
    animation: progress-slide 1.2s var(--ease-standard) infinite;
  }

  @keyframes progress-slide {
    from {
      transform: translateX(-100%);
    }

    to {
      transform: translateX(300%);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .progress__fill--indeterminate {
      width: 100%;
      animation: none;
      opacity: var(--opacity-disabled);
    }
  }
</style>

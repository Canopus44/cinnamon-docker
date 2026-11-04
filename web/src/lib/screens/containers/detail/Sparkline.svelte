<script lang="ts">
  type Props = {
    values: number[];
    label: string;
    format: (value: number) => string;
  };

  let { values, label, format }: Props = $props();

  const viewHeight = 30;

  const stats = $derived.by(() => {
    if (values.length === 0) return null;
    let min = values[0] ?? 0;
    let max = values[0] ?? 0;
    for (const value of values) {
      min = Math.min(min, value);
      max = Math.max(max, value);
    }
    return { min, max, current: values[values.length - 1] ?? 0 };
  });

  const points = $derived.by(() => {
    if (!stats || values.length === 0) return "";
    const range = stats.max - stats.min || 1;
    return values
      .map((value, index) => {
        const x = values.length === 1 ? 50 : (index / (values.length - 1)) * 100;
        const y = viewHeight - ((value - stats.min) / range) * viewHeight;
        return `${x.toFixed(2)},${y.toFixed(2)}`;
      })
      .join(" ");
  });

  const accessibleLabel = $derived(
    stats
      ? `${label}: mínimo ${format(stats.min)}, máximo ${format(stats.max)}, actual ${format(stats.current)}`
      : `${label}: sin muestras`,
  );
</script>

<figure class="sparkline">
  <figcaption class="sparkline__label">{label}</figcaption>

  <div class="sparkline__chart">
    <svg
      viewBox="0 0 100 {viewHeight}"
      preserveAspectRatio="none"
      role="img"
      aria-label={accessibleLabel}
    >
      {#if points}
        <polyline class="sparkline__line" points={points} vector-effect="non-scaling-stroke" />
      {/if}
    </svg>
  </div>

  <div class="sparkline__values num">
    {#if stats}
      <span>mín. {format(stats.min)}</span>
      <span>máx. {format(stats.max)}</span>
      <span>actual {format(stats.current)}</span>
    {:else}
      <span>Sin muestras</span>
    {/if}
  </div>
</figure>

<style>
  .sparkline {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }

  .sparkline__label {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .sparkline__chart {
    height: var(--space-12);
    border-bottom: var(--border-width) solid var(--color-border);
    color: var(--color-accent);
  }

  .sparkline__chart svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  .sparkline__line {
    fill: none;
    stroke: currentColor;
    stroke-width: var(--border-width);
    stroke-linejoin: round;
  }

  .sparkline__values {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }
</style>

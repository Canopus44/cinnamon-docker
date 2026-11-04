<script lang="ts">
  type Variant = "row" | "block";

  type Props = {
    rows?: number;
    variant?: Variant;
    width?: string;
  };

  let { rows = 1, variant = "row", width }: Props = $props();

  const items = $derived(Array.from({ length: Math.max(1, rows) }, (_, index) => index));
</script>

<div class="skeleton" class:skeleton--block={variant === "block"} aria-hidden="true">
  {#each items as item (item)}
    <span class="skeleton__bar" style:width={width}></span>
  {/each}
</div>

<style>
  .skeleton {
    display: flex;
    flex-direction: column;
    gap: var(--skeleton-row-gap);
  }

  .skeleton__bar {
    height: var(--skeleton-height);
    border-radius: var(--radius-sm);
    background: var(--color-skeleton);
    animation: skeleton-pulse 1.4s var(--ease-standard) infinite alternate;
  }

  .skeleton--block .skeleton__bar {
    height: var(--skeleton-block-height);
    border-radius: var(--radius-md);
  }

  @keyframes skeleton-pulse {
    from {
      background: var(--color-skeleton);
    }

    to {
      background: var(--color-skeleton-highlight);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .skeleton__bar {
      animation: none;
    }
  }
</style>

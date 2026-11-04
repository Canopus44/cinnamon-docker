<script lang="ts">
  type Size = "sm" | "md" | "lg";

  type Props = {
    size?: Size;
    label?: string;
  };

  let { size = "md", label = "Cargando" }: Props = $props();
</script>

<span class="spinner spinner--{size}" role="status" aria-label={label}></span>

<style>
  .spinner {
    display: inline-block;
    border: var(--spinner-border-width) solid var(--color-border-strong);
    border-top-color: var(--color-accent);
    border-radius: var(--radius-full);
    animation: spinner-rotate var(--duration-slow) linear infinite;
  }

  .spinner--sm {
    width: var(--spinner-size-sm);
    height: var(--spinner-size-sm);
  }

  .spinner--md {
    width: var(--spinner-size-md);
    height: var(--spinner-size-md);
  }

  .spinner--lg {
    width: var(--spinner-size-lg);
    height: var(--spinner-size-lg);
  }

  @keyframes spinner-rotate {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation: none;
      border-top-color: var(--color-border-strong);
    }
  }
</style>

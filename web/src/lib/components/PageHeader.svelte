<script lang="ts">
  import { ChevronRight } from "lucide-svelte";
  import type { Snippet } from "svelte";

  export type Crumb = {
    label: string;
    href?: string;
  };

  type Props = {
    title: string;
    subtitle?: string;
    breadcrumb?: Crumb[];
    actions?: Snippet;
  };

  let { title, subtitle, breadcrumb, actions }: Props = $props();
</script>

<header class="page-header">
  <div class="page-header__text">
    {#if breadcrumb && breadcrumb.length > 0}
      <nav class="page-header__breadcrumb" aria-label="Ruta de navegación">
        {#each breadcrumb as crumb, index (crumb.label)}
          {#if index > 0}
            <ChevronRight class="icon icon--xs" aria-hidden="true" />
          {/if}
          {#if crumb.href}
            <a href={crumb.href}>{crumb.label}</a>
          {:else}
            <span aria-current="page">{crumb.label}</span>
          {/if}
        {/each}
      </nav>
    {/if}

    <h1 class="page-header__title">{title}</h1>

    {#if subtitle}
      <p class="page-header__subtitle">{subtitle}</p>
    {/if}
  </div>

  {#if actions}
    <div class="page-header__actions">{@render actions()}</div>
  {/if}
</header>

<style>
  .page-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
    min-width: 0;
  }

  .page-header__text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
  }

  .page-header__breadcrumb {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--color-text-subtle);
    font-size: var(--text-xs);
  }

  .page-header__breadcrumb a {
    color: var(--color-text-subtle);
  }

  .page-header__breadcrumb a:hover {
    color: var(--color-text);
  }

  .page-header__title {
    font-size: var(--text-2xl);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-title);
    line-height: var(--leading-2xl);
  }

  .page-header__subtitle {
    max-width: var(--layout-panel-width);
    color: var(--color-text-muted);
    font-size: var(--text-sm);
    line-height: var(--leading-sm);
  }

  .page-header__actions {
    display: flex;
    align-items: center;
    gap: var(--control-gap);
    flex-wrap: wrap;
  }
</style>

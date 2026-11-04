<script lang="ts">
  import Checkbox from "../../components/Checkbox.svelte";
  import SearchField from "../../components/SearchField.svelte";
  import SegmentedControl, { type SegmentOption } from "../../components/SegmentedControl.svelte";
  import Select, { type SelectOption } from "../../components/Select.svelte";
  import Toolbar from "../../components/Toolbar.svelte";
  import {
    isContainerSortKey,
    type ContainerFilter,
    type ContainerSortKey,
  } from "../../containers/format";

  type Props = {
    query: string;
    filter: ContainerFilter;
    sort: ContainerSortKey;
    grouped: boolean;
    count: number;
    total: number;
    onquery: (value: string) => void;
    onfilter: (value: ContainerFilter) => void;
    onsort: (value: ContainerSortKey) => void;
    ongrouped: (value: boolean) => void;
  };

  let {
    query,
    filter,
    sort,
    grouped,
    count,
    total,
    onquery,
    onfilter,
    onsort,
    ongrouped,
  }: Props = $props();

  const stateFilters: SegmentOption[] = [
    { value: "all", label: "Todos" },
    { value: "running", label: "En ejecución" },
    { value: "stopped", label: "Detenidos" },
  ];

  const sortOptions: SelectOption[] = [
    { value: "name", label: "Nombre" },
    { value: "state", label: "Estado" },
    { value: "cpu", label: "CPU" },
    { value: "ram", label: "RAM" },
    { value: "created", label: "Creado" },
  ];

  const summary = $derived(
    count === total
      ? `${total} ${total === 1 ? "contenedor" : "contenedores"}`
      : `${count} de ${total} contenedores`,
  );

  let groupLocal = $state(false);

  $effect(() => {
    groupLocal = grouped;
  });

  $effect(() => {
    if (groupLocal !== grouped) ongrouped(groupLocal);
  });

  function onFilterChange(value: string): void {
    if (value === "all" || value === "running" || value === "stopped") onfilter(value);
  }

  function onSortChange(value: string): void {
    if (isContainerSortKey(value)) onsort(value);
  }
</script>

<Toolbar>
  {#snippet search()}
    <SearchField
      value={query}
      label="Buscar contenedores"
      placeholder="Buscar por nombre, imagen, ID o proyecto"
      oninput={onquery}
    />
  {/snippet}

  {#snippet filters()}
    <SegmentedControl
      label="Filtrar por estado"
      options={stateFilters}
      value={filter}
      onchange={onFilterChange}
    />

    <Select
      label="Ordenar por"
      options={sortOptions}
      value={sort}
      onchange={onSortChange}
    />

    <Checkbox label="Agrupar por proyecto" bind:checked={groupLocal} />
  {/snippet}

  <span class="count">{summary}</span>
</Toolbar>

<style>
  .count {
    color: var(--color-text-subtle);
    font-size: var(--text-sm);
    white-space: nowrap;
  }
</style>

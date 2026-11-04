<script lang="ts">
  import { MotionGlobalConfig } from "motion";
  import { Boxes, RefreshCw, Trash2 } from "lucide-svelte";
  import Badge from "../lib/components/Badge.svelte";
  import Button from "../lib/components/Button.svelte";
  import Checkbox from "../lib/components/Checkbox.svelte";
  import ConfirmDialog from "../lib/components/ConfirmDialog.svelte";
  import Dialog from "../lib/components/Dialog.svelte";
  import EmptyState from "../lib/components/EmptyState.svelte";
  import ErrorState from "../lib/components/ErrorState.svelte";
  import IconButton from "../lib/components/IconButton.svelte";
  import Menu from "../lib/components/Menu.svelte";
  import MenuItem from "../lib/components/MenuItem.svelte";
  import PageHeader from "../lib/components/PageHeader.svelte";
  import ProgressBar from "../lib/components/ProgressBar.svelte";
  import SearchField from "../lib/components/SearchField.svelte";
  import SegmentedControl from "../lib/components/SegmentedControl.svelte";
  import Select from "../lib/components/Select.svelte";
  import Skeleton from "../lib/components/Skeleton.svelte";
  import Spinner from "../lib/components/Spinner.svelte";
  import StatusBadge, { type DockerStatus } from "../lib/components/StatusBadge.svelte";
  import Switch from "../lib/components/Switch.svelte";
  import Tabs from "../lib/components/Tabs.svelte";
  import TextField from "../lib/components/TextField.svelte";
  import Toaster from "../lib/components/Toaster.svelte";
  import Toolbar from "../lib/components/Toolbar.svelte";
  import Tooltip from "../lib/components/Tooltip.svelte";
  import VirtualList from "../lib/components/VirtualList.svelte";
  import { toasts, type ToastKind } from "../lib/stores/toasts.svelte";

  type Theme = "dark" | "light";

  const dockerStatuses: DockerStatus[] = [
    "running",
    "exited",
    "paused",
    "restarting",
    "created",
    "dead",
    "removing",
  ];

  const themeOptions = [
    { value: "dark", label: "Oscuro" },
    { value: "light", label: "Claro" },
  ];

  const motionOptions = [
    { value: "no", label: "Normal" },
    { value: "yes", label: "Reducido" },
  ];

  const selectOptions = [
    { value: "uno", label: "Opción 1" },
    { value: "dos", label: "Opción 2" },
    { value: "tres", label: "Opción 3 (deshabilitada)", disabled: true },
  ];

  const tabs = [
    { id: "resumen", label: "Resumen" },
    { id: "detalle", label: "Detalle" },
    { id: "ajustes", label: "Ajustes" },
  ];

  const segments = [
    { value: "lista", label: "Lista" },
    { value: "tabla", label: "Tabla" },
    { value: "cuadricula", label: "Cuadrícula" },
  ];

  const rows = Array.from({ length: 500 }, (_, index) => `Elemento ${index + 1}`);

  let theme = $state<Theme>(
    document.documentElement.dataset.theme === "light" ? "light" : "dark",
  );
  let reducedMotion = $state(false);
  let textValue = $state("");
  let searchValue = $state("");
  let selectValue = $state("uno");
  let checked = $state(true);
  let switched = $state(false);
  let tab = $state("resumen");
  let segment = $state("lista");
  let dialogOpen = $state(false);
  let confirmOpen = $state(false);
  let dialogBusy = $state(false);

  function setTheme(next: string) {
    theme = next === "light" ? "light" : "dark";
    document.documentElement.dataset.theme = theme;
  }

  function setReducedMotion(next: string) {
    reducedMotion = next === "yes";
    MotionGlobalConfig.skipAnimations = reducedMotion;
  }

  function pushToast(kind: ToastKind) {
    const labels: Record<ToastKind, string> = {
      success: "Operación completada",
      warning: "Aviso de ejemplo",
      error: "Error de ejemplo",
      info: "Información de ejemplo",
    };
    toasts.push({
      kind,
      title: labels[kind],
      message: "Mensaje de ejemplo del sistema de notificaciones.",
      duration: kind === "error" ? null : undefined,
    });
  }

  function pushMenuToast() {
    toasts.push({ kind: "info", title: "Elemento 1 activado" });
  }
</script>

<div class="qa" class:qa--reduced-motion={reducedMotion}>
  <PageHeader
    title="Kitchen sink"
    subtitle="Página de QA del sistema de diseño. Solo en desarrollo, mediante ?kit."
    breadcrumb={[{ label: "Desarrollo" }, { label: "Kitchen sink" }]}
  >
    {#snippet actions()}
      <SegmentedControl
        label="Tema"
        options={themeOptions}
        value={theme}
        onchange={setTheme}
      />
      <SegmentedControl
        label="Movimiento"
        options={motionOptions}
        value={reducedMotion ? "yes" : "no"}
        onchange={setReducedMotion}
      />
    {/snippet}
  </PageHeader>

  <p class="qa__note">
    Estado hover: no se puede forzar desde la página. Pasa el cursor sobre los controles.
    El foco visible se alcanza con Tab y las flechas dentro de menús, pestañas y segmentos.
  </p>

  <section class="qa__section" aria-labelledby="qa-buttons">
    <h2 class="qa__title" id="qa-buttons">Botones</h2>
    <div class="qa__card">
      <div class="qa__row">
        <Button variant="primary">Primario</Button>
        <Button variant="secondary">Secundario</Button>
        <Button variant="ghost">Fantasma</Button>
        <Button variant="danger">Peligro</Button>
      </div>
      <div class="qa__row">
        <Button variant="primary" size="sm">Pequeño</Button>
        <Button variant="primary" loading>Guardando</Button>
        <Button variant="secondary" disabled>Deshabilitado</Button>
        <Button variant="secondary">
          {#snippet icon()}
            <RefreshCw class="icon icon--sm" aria-hidden="true" />
          {/snippet}
          Con icono
        </Button>
      </div>
      <div class="qa__row">
        <IconButton label="Actualizar" title="Actualizar">
          <RefreshCw class="icon icon--sm" aria-hidden="true" />
        </IconButton>
        <IconButton label="Eliminar" title="Eliminar" disabled>
          <Trash2 class="icon icon--sm" aria-hidden="true" />
        </IconButton>
        <Spinner size="sm" />
        <Spinner size="md" />
        <Spinner size="lg" />
      </div>
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-fields">
    <h2 class="qa__title" id="qa-fields">Campos</h2>
    <div class="qa__card qa__fields">
      <TextField label="Texto normal" bind:value={textValue} hint="Texto de ayuda de ejemplo." />
      <TextField label="Con error" value="Valor de ejemplo" error="Mensaje de error de ejemplo." />
      <TextField label="Deshabilitado" value="Valor de ejemplo" disabled />
      <SearchField bind:value={searchValue} label="Buscar elementos" />
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-selection">
    <h2 class="qa__title" id="qa-selection">Selección</h2>
    <div class="qa__card qa__fields">
      <Select label="Selector" options={selectOptions} bind:value={selectValue} hint="Opciones de ejemplo." />
      <Select label="Selector con error" options={selectOptions} value="" error="Selecciona una opción." />
      <Checkbox label="Casilla" description="Descripción de ejemplo." bind:checked />
      <Checkbox label="Casilla deshabilitada" description="No interactiva." checked={false} disabled />
      <Switch label="Interruptor" description="Estado activo o inactivo." bind:checked={switched} />
      <Switch label="Interruptor deshabilitado" checked={false} disabled />
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-status">
    <h2 class="qa__title" id="qa-status">Estado y badges</h2>
    <div class="qa__card">
      <div class="qa__row">
        {#each dockerStatuses as status (status)}
          <StatusBadge {status} />
        {/each}
      </div>
      <div class="qa__row">
        <Badge variant="neutral">Neutral</Badge>
        <Badge variant="info">Información</Badge>
        <Badge variant="success">Éxito</Badge>
        <Badge variant="warning">Aviso</Badge>
        <Badge variant="danger">Peligro</Badge>
      </div>
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-progress">
    <h2 class="qa__title" id="qa-progress">Progreso y carga</h2>
    <div class="qa__card">
      <ProgressBar value={42} label="Progreso determinado" />
      <ProgressBar value={100} label="Progreso completo" />
      <ProgressBar label="Progreso indeterminado" />
      <Skeleton rows={3} />
      <Skeleton variant="block" />
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-navigation">
    <h2 class="qa__title" id="qa-navigation">Navegación</h2>
    <div class="qa__card">
      <Tabs label="Pestañas de ejemplo" {tabs} bind:value={tab}>
        {#snippet panel(value)}
          <p class="qa__text">Contenido de la pestaña {value}.</p>
        {/snippet}
      </Tabs>
      <SegmentedControl
        label="Vista"
        options={segments}
        bind:value={segment}
      />
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-toolbar">
    <h2 class="qa__title" id="qa-toolbar">Toolbar</h2>
    <div class="qa__card">
      <Toolbar>
        {#snippet search()}
          <SearchField bind:value={searchValue} label="Buscar en la barra" />
        {/snippet}
        {#snippet filters()}
          <Button variant="secondary" size="sm">Filtro</Button>
        {/snippet}
        {#snippet actions()}
          <Button variant="primary" size="sm">Acción</Button>
        {/snippet}
      </Toolbar>
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-overlays">
    <h2 class="qa__title" id="qa-overlays">Diálogos, menú y tooltip</h2>
    <div class="qa__card">
      <div class="qa__row">
        <Button variant="secondary" onclick={() => (dialogOpen = true)}>Abrir diálogo</Button>
        <Button variant="danger" onclick={() => (confirmOpen = true)}>Abrir confirmación</Button>
        <Menu label="Abrir menú de ejemplo">
          <MenuItem onclick={pushMenuToast}>Elemento 1</MenuItem>
          <MenuItem onclick={pushMenuToast}>Elemento 2</MenuItem>
          <MenuItem separator />
          <MenuItem disabled>Elemento deshabilitado</MenuItem>
          <MenuItem destructive onclick={() => pushToast("warning")}>Eliminar elemento</MenuItem>
        </Menu>
        <Tooltip content="Texto de ayuda de ejemplo">
          <Button variant="ghost">Enfocable con tooltip</Button>
        </Tooltip>
      </div>
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-toasts">
    <h2 class="qa__title" id="qa-toasts">Notificaciones</h2>
    <div class="qa__card">
      <div class="qa__row">
        <Button variant="secondary" onclick={() => pushToast("success")}>Éxito</Button>
        <Button variant="secondary" onclick={() => pushToast("info")}>Información</Button>
        <Button variant="secondary" onclick={() => pushToast("warning")}>Aviso</Button>
        <Button variant="secondary" onclick={() => pushToast("error")}>Error</Button>
        <Button variant="ghost" onclick={() => toasts.clear()}>Limpiar</Button>
      </div>
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-states">
    <h2 class="qa__title" id="qa-states">Estados vacíos y de error</h2>
    <div class="qa__grid">
      <EmptyState
        title="Sin elementos"
        description="Descripción de ejemplo para un estado vacío."
      >
        {#snippet icon()}
          <Boxes class="icon icon--lg" aria-hidden="true" />
        {/snippet}
        {#snippet action()}
          <Button variant="primary" size="sm">Crear elemento</Button>
        {/snippet}
      </EmptyState>

      <ErrorState
        title="Error de ejemplo"
        message="No se pudo completar la operación de ejemplo."
        details="detalle: valor de ejemplo en una línea"
      >
        {#snippet action()}
          <Button variant="secondary" size="sm">Reintentar</Button>
        {/snippet}
      </ErrorState>
    </div>
  </section>

  <section class="qa__section" aria-labelledby="qa-virtual">
    <h2 class="qa__title" id="qa-virtual">Lista virtual (500 filas)</h2>
    <div class="qa__virtual">
      <VirtualList items={rows} rowHeight={32} label="Elementos de ejemplo">
        {#snippet row(item, index)}
          <span class="mono qa__index">{String(index + 1).padStart(3, "0")}</span>
          <span class="truncate">{item}</span>
        {/snippet}
      </VirtualList>
    </div>
  </section>

  <Dialog
    bind:open={dialogOpen}
    title="Diálogo de ejemplo"
    description="Descripción de ejemplo del diálogo."
    busy={dialogBusy}
  >
    <p class="qa__text">
      Contenido de ejemplo. Escape cierra el diálogo y el foco vuelve al botón que lo abrió.
    </p>
    {#snippet actions()}
      <Button variant="ghost" onclick={() => (dialogOpen = false)}>Cancelar</Button>
      <Button
        variant="primary"
        loading={dialogBusy}
        onclick={() => {
          dialogBusy = true;
          setTimeout(() => {
            dialogBusy = false;
            dialogOpen = false;
          }, 600);
        }}
      >
        Aceptar
      </Button>
    {/snippet}
  </Dialog>

  <ConfirmDialog
    bind:open={confirmOpen}
    title="Confirmar acción"
    message="Esta acción de ejemplo es destructiva."
    confirmLabel="Eliminar"
    destructive
    onconfirm={() => (confirmOpen = false)}
  />

  <Toaster />
</div>

<style>
  .qa {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-height: 100%;
    padding: var(--space-6);
    overflow: auto;
    background: var(--color-bg);
    color: var(--color-text);
  }

  .qa__note {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .qa__section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .qa__title {
    font-size: var(--text-md);
    font-weight: var(--weight-semibold);
    letter-spacing: var(--tracking-tight);
  }

  .qa__card {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .qa__fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    align-items: start;
  }

  .qa__grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr));
    gap: var(--space-4);
  }

  .qa__row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--control-gap);
  }

  .qa__text {
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  .qa__virtual {
    height: 20rem;
    border: var(--border-width) solid var(--color-border);
    border-radius: var(--radius-md);
    background: var(--color-surface-1);
  }

  .qa__index {
    color: var(--color-text-subtle);
  }

  .qa--reduced-motion :global(*),
  .qa--reduced-motion :global(*::before),
  .qa--reduced-motion :global(*::after) {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }
</style>

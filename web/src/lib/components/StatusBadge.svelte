<script lang="ts">
  import {
    CirclePlus,
    CircleX,
    Pause,
    Play,
    RotateCw,
    Square,
    Trash2,
  } from "lucide-svelte";
  import Badge from "./Badge.svelte";

  export type DockerStatus =
    | "running"
    | "exited"
    | "paused"
    | "restarting"
    | "created"
    | "dead"
    | "removing";

  type Variant = "neutral" | "info" | "success" | "warning" | "danger";

  const statuses: Record<DockerStatus, { label: string; variant: Variant; icon: typeof Play }> = {
    running: { label: "En ejecución", variant: "success", icon: Play },
    exited: { label: "Detenido", variant: "neutral", icon: Square },
    paused: { label: "Pausado", variant: "warning", icon: Pause },
    restarting: { label: "Reiniciando", variant: "info", icon: RotateCw },
    created: { label: "Creado", variant: "info", icon: CirclePlus },
    dead: { label: "Fallido", variant: "danger", icon: CircleX },
    removing: { label: "Eliminando", variant: "neutral", icon: Trash2 },
  };

  type Props = {
    status: DockerStatus;
  };

  let { status }: Props = $props();

  const meta = $derived(statuses[status]);
  const Icon = $derived(meta.icon);
</script>

<Badge variant={meta.variant} title={status}>
  {#snippet icon()}
    <Icon class="icon icon--xs" aria-hidden="true" />
  {/snippet}
  {meta.label}
</Badge>

import { invoke } from "@tauri-apps/api/core";
import type {
  AppError,
  AppInfo,
  BulkResult,
  ContainerDto,
  CreateContainerSpec,
  CreatedContainerDto,
  CreatedNetworkDto,
  CreateNetworkSpec,
  DaemonStatus,
  ExportedLogDto,
  ImageDto,
  ImageHistoryDto,
  JsonValue,
  NetworkDetailDto,
  NetworkDto,
  NetworkPruneResultDto,
  PruneResultDto,
  SystemDiskUsageDto,
  SystemPruneRequest,
  SystemPruneResultDto,
  VolumeDto,
} from "./types";

export type ContainerAction = "start" | "stop" | "restart" | "pause" | "unpause";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function optionalString(value: unknown): string | null {
  return typeof value === "string" ? value : null;
}

export function normalizeError(error: unknown): AppError {
  if (isRecord(error) && typeof error.code === "string" && typeof error.message === "string") {
    return {
      code: error.code,
      message: error.message,
      detail: optionalString(error.detail),
      action: optionalString(error.action),
      retryable: typeof error.retryable === "boolean" ? error.retryable : false,
    };
  }

  return {
    code: "internal",
    message: "La operación no se pudo completar",
    detail: String(error),
    action: null,
    retryable: false,
  };
}

export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw normalizeError(error);
  }
}

export function appInfo(): Promise<AppInfo> {
  return invokeCommand<AppInfo>("app_info");
}

export function daemonStatus(): Promise<DaemonStatus> {
  return invokeCommand<DaemonStatus>("daemon_status");
}

export function daemonRetry(): Promise<DaemonStatus> {
  return invokeCommand<DaemonStatus>("daemon_retry");
}

export function dockerInfo(): Promise<JsonValue> {
  return invokeCommand<JsonValue>("docker_info");
}

export function engineStart(): Promise<DaemonStatus> {
  return invokeCommand<DaemonStatus>("engine_start");
}

export function engineStop(): Promise<DaemonStatus> {
  return invokeCommand<DaemonStatus>("engine_stop");
}

export function appQuit(): Promise<void> {
  return invokeCommand<void>("app_quit");
}

export function containersList(): Promise<ContainerDto[]> {
  return invokeCommand<ContainerDto[]>("containers_list");
}

export function containerInspect(id: string): Promise<JsonValue> {
  return invokeCommand<JsonValue>("container_inspect", { id });
}

export function containerStart(id: string): Promise<void> {
  return invokeCommand<void>("container_start", { id });
}

export function containerStop(id: string): Promise<void> {
  return invokeCommand<void>("container_stop", { id });
}

export function containerRestart(id: string): Promise<void> {
  return invokeCommand<void>("container_restart", { id });
}

export function containerPause(id: string): Promise<void> {
  return invokeCommand<void>("container_pause", { id });
}

export function containerUnpause(id: string): Promise<void> {
  return invokeCommand<void>("container_unpause", { id });
}

export function containerRemove(id: string, removeVolumes: boolean): Promise<void> {
  return invokeCommand<void>("container_remove", { id, removeVolumes });
}

export function containersAction(ids: string[], action: ContainerAction): Promise<BulkResult> {
  return invokeCommand<BulkResult>("containers_action", { ids, action });
}

export function containersRemove(ids: string[], removeVolumes: boolean): Promise<BulkResult> {
  return invokeCommand<BulkResult>("containers_remove", { ids, removeVolumes });
}

export function containerCreate(spec: CreateContainerSpec): Promise<CreatedContainerDto> {
  return invokeCommand<CreatedContainerDto>("container_create", { spec });
}

export function imagesList(): Promise<ImageDto[]> {
  return invokeCommand<ImageDto[]>("images_list");
}

export function imageInspect(id: string): Promise<JsonValue> {
  return invokeCommand<JsonValue>("image_inspect", { id });
}

export function imageHistory(id: string): Promise<ImageHistoryDto[]> {
  return invokeCommand<ImageHistoryDto[]>("image_history", { id });
}

export function imageRemove(id: string, force: boolean): Promise<void> {
  return invokeCommand<void>("image_remove", { id, force });
}

export function imagesPrune(all: boolean): Promise<PruneResultDto> {
  return invokeCommand<PruneResultDto>("images_prune", { all });
}

export function imageUsage(id: string): Promise<string[]> {
  return invokeCommand<string[]>("image_usage", { id });
}

export function volumesList(): Promise<VolumeDto[]> {
  return invokeCommand<VolumeDto[]>("volumes_list");
}

export function volumeInspect(name: string): Promise<JsonValue> {
  return invokeCommand<JsonValue>("volume_inspect", { name });
}

export function volumeCreate(
  name: string | null,
  driver: string | null,
  labels: Record<string, string>,
): Promise<VolumeDto> {
  return invokeCommand<VolumeDto>("volume_create", { name, driver, labels });
}

export function volumeRemove(name: string, force: boolean): Promise<void> {
  return invokeCommand<void>("volume_remove", { name, force });
}

export function volumesPrune(): Promise<PruneResultDto> {
  return invokeCommand<PruneResultDto>("volumes_prune");
}

export function volumeUsage(name: string): Promise<string[]> {
  return invokeCommand<string[]>("volume_usage", { name });
}

export function networksList(): Promise<NetworkDto[]> {
  return invokeCommand<NetworkDto[]>("networks_list");
}

export function networkInspect(name: string): Promise<NetworkDetailDto> {
  return invokeCommand<NetworkDetailDto>("network_inspect", { name });
}

export function networkCreate(spec: CreateNetworkSpec): Promise<CreatedNetworkDto> {
  return invokeCommand<CreatedNetworkDto>("network_create", { spec });
}

export function networkRemove(name: string): Promise<void> {
  return invokeCommand<void>("network_remove", { name });
}

export function networksPrune(): Promise<NetworkPruneResultDto> {
  return invokeCommand<NetworkPruneResultDto>("networks_prune");
}

export function networkConnect(name: string, container: string): Promise<void> {
  return invokeCommand<void>("network_connect", { name, container });
}

export function networkDisconnect(
  name: string,
  container: string,
  force: boolean,
): Promise<void> {
  return invokeCommand<void>("network_disconnect", { name, container, force });
}

export function systemDf(): Promise<SystemDiskUsageDto> {
  return invokeCommand<SystemDiskUsageDto>("system_df");
}

export function systemPrune(request: SystemPruneRequest): Promise<SystemPruneResultDto> {
  return invokeCommand<SystemPruneResultDto>("system_prune", { request });
}

export function exportContainerLogs(
  id: string,
  timestamps: boolean,
  tail: number,
): Promise<ExportedLogDto> {
  return invokeCommand<ExportedLogDto>("export_container_logs", { id, timestamps, tail });
}

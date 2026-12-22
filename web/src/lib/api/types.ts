export type JsonValue =
  | string
  | number
  | boolean
  | null
  | JsonValue[]
  | { [key: string]: JsonValue };

export type AppError = {
  code: string;
  message: string;
  detail: string | null;
  action: string | null;
  retryable: boolean;
};

export type DaemonState = "running" | "stopped" | "permissionDenied" | "error";

export type DaemonStatus = {
  state: DaemonState;
  version: string | null;
  apiVersion: string | null;
  os: string | null;
  arch: string | null;
  name: string | null;
  error: AppError | null;
  canStartEngine: boolean;
  canManageEngine: boolean;
};

export type PortDto = {
  privatePort: number;
  publicPort: number | null;
  ip: string | null;
  protocol: string;
};

export type ContainerDto = {
  id: string;
  name: string;
  image: string;
  imageId: string;
  state: string;
  status: string;
  health: string;
  created: number;
  ports: PortDto[];
  composeProject: string | null;
  composeService: string | null;
  restartPolicy: string | null;
};

export type ImageDto = {
  id: string;
  tags: string[];
  digests: string[];
  created: number;
  size: number;
  sharedSize: number;
  containers: number;
  dangling: boolean;
  usedBy: string[];
};

export type ImageHistoryDto = {
  id: string;
  created: number;
  createdBy: string;
  size: number;
  comment: string;
  tags: string[];
};

export type VolumeDto = {
  name: string;
  driver: string;
  mountpoint: string;
  createdAt: string | null;
  scope: string | null;
  labels: Record<string, string>;
  size: number | null;
  refCount: number | null;
};

export type PruneResultDto = {
  deleted: string[];
  spaceReclaimed: number;
};

export type NetworkDto = {
  id: string;
  name: string;
  driver: string;
  scope: string;
  created: string | null;
  internal: boolean;
  attachable: boolean;
  ingress: boolean;
  enableIpv4: boolean | null;
  enableIpv6: boolean | null;
  subnets: string[];
  gateways: string[];
  labels: Record<string, string>;
};

export type NetworkContainerDto = {
  id: string;
  name: string;
  ipv4Address: string | null;
  ipv6Address: string | null;
};

export type NetworkDetailDto = {
  network: NetworkDto;
  containers: NetworkContainerDto[];
  options: Record<string, string>;
};

export type CreateNetworkSpec = {
  name: string;
  driver: string | null;
  internal: boolean;
  attachable: boolean;
  labels: Record<string, string>;
};

export type CreatedNetworkDto = {
  id: string;
  warning: string | null;
};

export type NetworkPruneResultDto = {
  deleted: string[];
};

export type UsageCategoryDto = {
  total: number;
  reclaimable: number;
  items: number;
};

export type SystemDiskUsageDto = {
  images: UsageCategoryDto;
  containers: UsageCategoryDto;
  volumes: UsageCategoryDto;
  buildCache: UsageCategoryDto;
};

export type SystemPruneRequest = {
  containers: boolean;
  networks: boolean;
  buildCache: boolean;
};

export type SystemPruneResultDto = {
  containersDeleted: string[];
  networksDeleted: string[];
  buildCacheDeleted: string[];
  spaceReclaimed: number;
  warnings: string[];
};

export type ExportedLogDto = {
  path: string;
  bytes: number;
};

export type BulkFailure = {
  id: string;
  error: AppError;
};

export type BulkResult = {
  succeeded: string[];
  failed: BulkFailure[];
};

export type PortSpec = {
  host: number;
  container: number;
  protocol: string;
};

export type VolumeMountSpec = {
  source: string;
  target: string;
  readOnly: boolean;
};

export type CreateContainerSpec = {
  image: string;
  name: string | null;
  ports: PortSpec[];
  env: string[];
  volumes: VolumeMountSpec[];
  command: string | null;
  autoStart: boolean;
};

export type CreatedContainerDto = {
  id: string;
  warnings: string[];
};

export type LogEvent = {
  kind: string;
  stream: string;
  text: string;
  message: string | null;
};

export type StatsEvent = {
  kind: string;
  cpu: number;
  memoryUsed: number;
  memoryLimit: number;
  memoryPercent: number;
  networkRx: number;
  networkTx: number;
  blockRead: number;
  blockWrite: number;
  pids: number;
  timestamp: number;
  message: string | null;
};

export type TerminalEvent = {
  kind: string;
  data: string;
  code: number | null;
  message: string | null;
};

export type PullEvent = {
  kind: string;
  status: string;
  id: string | null;
  current: number | null;
  total: number | null;
  message: string | null;
};

export type DockerEvent = {
  eventType: string;
  action: string;
  id: string;
  time: number;
  attributes: Record<string, string>;
};

export type AppInfo = {
  name: string;
  version: string;
  tauriVersion: string;
};

export type DaemonConnectionPayload = {
  message: string | null;
};

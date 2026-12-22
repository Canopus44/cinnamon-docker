import {
  containersList,
  imagesList,
  networksList,
  normalizeError,
  volumesList,
} from "../api/client";
import type { AppError, ContainerDto, ImageDto, NetworkDto, VolumeDto } from "../api/types";
import { daemon } from "./daemon.svelte";

export const resourceSections = ["containers", "images", "volumes", "networks"] as const;

export type ResourceSection = (typeof resourceSections)[number];

export function isResourceSection(value: string): value is ResourceSection {
  return (resourceSections as readonly string[]).includes(value);
}

type SectionFlags = Record<ResourceSection, boolean>;
type SectionErrors = Record<ResourceSection, AppError | null>;

const emptyFlags = (): SectionFlags => ({
  containers: false,
  images: false,
  volumes: false,
  networks: false,
});

const emptyErrors = (): SectionErrors => ({
  containers: null,
  images: null,
  volumes: null,
  networks: null,
});

let containers = $state<ContainerDto[]>([]);
let images = $state<ImageDto[]>([]);
let volumes = $state<VolumeDto[]>([]);
let networks = $state<NetworkDto[]>([]);
let loading = $state<SectionFlags>(emptyFlags());
let errors = $state<SectionErrors>(emptyErrors());

const inFlight: SectionFlags = emptyFlags();

function setLoading(section: ResourceSection, value: boolean) {
  loading = { ...loading, [section]: value };
}

function setError(section: ResourceSection, error: AppError | null) {
  errors = { ...errors, [section]: error };
}

function clear(section: ResourceSection) {
  if (section === "containers") containers = [];
  if (section === "images") images = [];
  if (section === "volumes") volumes = [];
  if (section === "networks") networks = [];
  setError(section, null);
}

async function load(section: ResourceSection): Promise<void> {
  if (!daemon.isRunning) {
    clear(section);
    return;
  }
  if (inFlight[section]) return;

  inFlight[section] = true;
  setLoading(section, true);
  setError(section, null);

  try {
    if (section === "containers") {
      containers = await containersList();
    } else if (section === "images") {
      images = await imagesList();
    } else if (section === "volumes") {
      volumes = await volumesList();
    } else {
      networks = await networksList();
    }
  } catch (error) {
    setError(section, normalizeError(error));
  } finally {
    inFlight[section] = false;
    setLoading(section, false);
  }
}

export const resources = {
  get containers(): ContainerDto[] {
    return containers;
  },
  get images(): ImageDto[] {
    return images;
  },
  get volumes(): VolumeDto[] {
    return volumes;
  },
  get networks(): NetworkDto[] {
    return networks;
  },
  get loading(): SectionFlags {
    return loading;
  },
  get errors(): SectionErrors {
    return errors;
  },

  loadContainers(): Promise<void> {
    return load("containers");
  },
  loadImages(): Promise<void> {
    return load("images");
  },
  loadVolumes(): Promise<void> {
    return load("volumes");
  },
  loadNetworks(): Promise<void> {
    return load("networks");
  },
  loadAll(): Promise<void[]> {
    return Promise.all([
      load("containers"),
      load("images"),
      load("volumes"),
      load("networks"),
    ]);
  },
  refresh(section: ResourceSection): Promise<void> {
    return load(section);
  },
};

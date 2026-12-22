import type { ResourceSection } from "./resources.svelte";

let queries = $state<Record<ResourceSection, string>>({
  containers: "",
  images: "",
  volumes: "",
  networks: "",
});

let focusRequest = $state(0);

export const search = {
  get focusRequest(): number {
    return focusRequest;
  },

  getQuery(section: ResourceSection): string {
    return queries[section];
  },

  setQuery(section: ResourceSection, value: string): void {
    if (queries[section] === value) return;
    queries = { ...queries, [section]: value };
  },

  clear(section: ResourceSection): void {
    this.setQuery(section, "");
  },

  focus(): void {
    focusRequest += 1;
  },
};

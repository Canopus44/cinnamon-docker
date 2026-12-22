<script lang="ts">
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { onMount, tick } from "svelte";
  import { normalizeError } from "./lib/api/client";
  import type { DaemonConnectionPayload, DaemonStatus, DockerEvent } from "./lib/api/types";
  import AppShell from "./lib/components/AppShell.svelte";
  import ShortcutsDialog from "./lib/components/ShortcutsDialog.svelte";
  import Toaster from "./lib/components/Toaster.svelte";
  import { router } from "./lib/router/router.svelte";
  import AboutScreen from "./lib/screens/AboutScreen.svelte";
  import ContainerDetailScreen from "./lib/screens/ContainerDetailScreen.svelte";
  import ContainersScreen from "./lib/screens/ContainersScreen.svelte";
  import ImageDetailScreen from "./lib/screens/ImageDetailScreen.svelte";
  import ImagesScreen from "./lib/screens/ImagesScreen.svelte";
  import NetworkDetailScreen from "./lib/screens/NetworkDetailScreen.svelte";
  import NetworksScreen from "./lib/screens/NetworksScreen.svelte";
  import SettingsScreen from "./lib/screens/SettingsScreen.svelte";
  import VolumeDetailScreen from "./lib/screens/VolumeDetailScreen.svelte";
  import VolumesScreen from "./lib/screens/VolumesScreen.svelte";
  import { daemon } from "./lib/stores/daemon.svelte";
  import {
    isResourceSection,
    resources,
    type ResourceSection,
  } from "./lib/stores/resources.svelte";
  import { search } from "./lib/stores/search.svelte";
  import { settings } from "./lib/stores/settings.svelte";
  import { toasts } from "./lib/stores/toasts.svelte";

  const fallbackInterval = 10_000;
  const eventDebounce = 120;

  const eventSections: Record<string, ResourceSection> = {
    container: "containers",
    image: "images",
    volume: "volumes",
    network: "networks",
  };

  let shortcutsOpen = $state(false);
  let refreshTimer: ReturnType<typeof setTimeout> | null = null;
  let fallbackTimer: ReturnType<typeof setInterval> | null = null;
  let unlisteners: UnlistenFn[] = [];
  let disposed = false;
  let lastRefresh = Date.now();
  const pendingRefresh = new Set<ResourceSection>();

  const section = $derived(router.route.section);
  const detail = $derived(router.route.id !== null);

  function refreshActive(): void {
    lastRefresh = Date.now();
    if (isResourceSection(section)) {
      if (daemon.isRunning) void resources.refresh(section);
      else void daemon.retry();
      return;
    }
    void daemon.refresh(true);
  }

  function onDockerEvent(event: DockerEvent): void {
    const mapped = eventSections[event.eventType];
    if (mapped) pendingRefresh.add(mapped);
    const active = router.route.section;
    if (isResourceSection(active)) pendingRefresh.add(active);

    if (refreshTimer !== null) clearTimeout(refreshTimer);
    refreshTimer = setTimeout(() => {
      refreshTimer = null;
      const sections = [...pendingRefresh];
      pendingRefresh.clear();
      for (const target of sections) void resources.refresh(target);
    }, eventDebounce);
  }

  function onTrayNavigate(payload: unknown): void {
    if (typeof payload !== "string" || !isResourceSection(payload)) return;
    router.navigate(`#/${payload}`);
  }

  function onTrayRefresh(): void {
    void daemon.refresh(true);
    refreshActive();
  }

  function onTrayError(payload: unknown): void {
    const error = normalizeError(payload);
    toasts.push({
      kind: "error",
      title: error.message,
      message: error.action ?? undefined,
    });
  }

  function onSingleInstance(): void {
    void daemon.refresh(true).then(() => resources.loadAll());
  }

  function isEditable(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false;
    if (target.isContentEditable) return true;
    return target.closest("input, textarea, select, [contenteditable='true']") !== null;
  }

  function onKeydown(event: KeyboardEvent): void {
    const mod = event.ctrlKey || event.metaKey;

    if (event.key === "Escape") {
      if (shortcutsOpen) {
        event.preventDefault();
        shortcutsOpen = false;
        return;
      }
      if (document.querySelector("dialog[open], [data-popover-open]")) return;
      if (router.route.id !== null) {
        event.preventDefault();
        router.navigate(`#/${router.route.section}`);
      }
      return;
    }

    if (shortcutsOpen || isEditable(event.target)) return;

    if (mod && event.key.toLowerCase() === "k") {
      event.preventDefault();
      if (!isResourceSection(router.route.section)) router.navigate("#/containers");
      search.focus();
      return;
    }

    if (mod && event.key.toLowerCase() === "r") {
      event.preventDefault();
      refreshActive();
      return;
    }

    if (mod || event.altKey) return;

    if (event.key === "?") {
      event.preventDefault();
      shortcutsOpen = true;
      return;
    }

    if (event.key === "1") {
      router.navigate("#/containers");
      return;
    }

    if (event.key === "2") {
      router.navigate("#/images");
      return;
    }

    if (event.key === "3") {
      router.navigate("#/volumes");
      return;
    }

    if (event.key === "4") {
      router.navigate("#/networks");
    }
  }

  function register(registration: Promise<UnlistenFn>): void {
    void registration
      .then((unlisten) => {
        if (disposed) unlisten();
        else unlisteners.push(unlisten);
      })
      .catch(() => {
        // Sin runtime de Tauri (por ejemplo, una vista previa en el navegador) no hay eventos.
      });
  }

  onMount(() => {
    settings.apply();
    void daemon.refresh();

    register(listen<DockerEvent>("docker://event", (event) => onDockerEvent(event.payload)));
    register(
      listen<DaemonStatus>("daemon://status", (event) => daemon.apply(event.payload)),
    );
    register(listen("daemon://connected", () => void daemon.refresh(true)));
    register(
      listen<DaemonConnectionPayload>("daemon://disconnected", () => void daemon.refresh(true)),
    );
    register(listen("tray://navigate", (event) => onTrayNavigate(event.payload)));
    register(listen("tray://refresh", () => onTrayRefresh()));
    register(listen("tray://error", (event) => onTrayError(event.payload)));
    register(listen("single-instance", () => onSingleInstance()));

    fallbackTimer = setInterval(() => {
      if (!daemon.isRunning) {
        void daemon.retry();
        return;
      }
      if (document.visibilityState !== "visible") return;
      if (Date.now() - lastRefresh < settings.refreshInterval) return;
      lastRefresh = Date.now();
      const active = router.route.section;
      if (isResourceSection(active)) void resources.refresh(active);
    }, fallbackInterval);

    window.addEventListener("keydown", onKeydown);

    return () => {
      disposed = true;
      window.removeEventListener("keydown", onKeydown);
      for (const unlisten of unlisteners) unlisten();
      unlisteners = [];
      if (refreshTimer !== null) {
        clearTimeout(refreshTimer);
        refreshTimer = null;
      }
      pendingRefresh.clear();
      if (fallbackTimer !== null) {
        clearInterval(fallbackTimer);
        fallbackTimer = null;
      }
    };
  });

  let lastRouteKey: string | null = null;

  $effect(() => {
    const route = router.route;
    const key = `${route.section}|${route.id ?? ""}|${route.tab ?? ""}`;
    if (key === lastRouteKey) return;
    const initial = lastRouteKey === null;
    lastRouteKey = key;

    void tick().then(() => {
      const main = document.getElementById("main-content");
      if (!main) return;
      if (initial) {
        main.scrollTop = 0;
        return;
      }
      const heading = main.querySelector<HTMLElement>("h1");
      if (heading) {
        if (!heading.hasAttribute("tabindex")) heading.setAttribute("tabindex", "-1");
        heading.focus({ preventScroll: true });
        main.scrollTop = 0;
        return;
      }
      main.focus({ preventScroll: true });
      main.scrollTop = 0;
    });
  });
</script>

<AppShell onopenshortcuts={() => (shortcutsOpen = true)}>
  {#if section === "containers"}
    {#if detail}
      <ContainerDetailScreen />
    {:else}
      <ContainersScreen />
    {/if}
  {:else if section === "images"}
    {#if detail}
      <ImageDetailScreen />
    {:else}
      <ImagesScreen />
    {/if}
  {:else if section === "volumes"}
    {#if detail}
      <VolumeDetailScreen />
    {:else}
      <VolumesScreen />
    {/if}
  {:else if section === "networks"}
    {#if detail}
      <NetworkDetailScreen />
    {:else}
      <NetworksScreen />
    {/if}
  {:else if section === "settings"}
    <SettingsScreen />
  {:else if section === "about"}
    <AboutScreen />
  {/if}
</AppShell>

<Toaster />
<ShortcutsDialog bind:open={shortcutsOpen} />

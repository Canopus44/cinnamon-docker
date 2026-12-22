export const routeSections = [
  "containers",
  "images",
  "volumes",
  "networks",
  "settings",
  "about",
] as const;

export type RouteSection = (typeof routeSections)[number];

export type Route = {
  section: RouteSection;
  id: string | null;
  tab: string | null;
};

const defaultRoute: Route = { section: "containers", id: null, tab: null };
const defaultHash = "#/containers";

function isRouteSection(value: string): value is RouteSection {
  return (routeSections as readonly string[]).includes(value);
}

function decode(segment: string): string | null {
  try {
    return decodeURIComponent(segment);
  } catch {
    return null;
  }
}

function parseHash(hash: string): Route | null {
  const raw = hash.startsWith("#") ? hash.slice(1) : hash;
  const path = raw.split("?")[0] ?? "";
  const segments = path.split("/").filter(Boolean);

  const head = segments[0];
  if (!head || !isRouteSection(head)) return null;

  if (head === "settings" || head === "about") {
    return segments.length === 1 ? { section: head, id: null, tab: null } : null;
  }

  if (head === "images" || head === "volumes" || head === "networks") {
    if (segments.length === 1) return { section: head, id: null, tab: null };
    if (segments.length !== 2) return null;
    const id = decode(segments[1] ?? "");
    return id ? { section: head, id, tab: null } : null;
  }

  if (segments.length === 1) return { section: "containers", id: null, tab: null };
  if (segments.length < 3 || segments.length > 3) return null;
  const id = decode(segments[1] ?? "");
  const tab = decode(segments[2] ?? "");
  if (!id || !tab) return null;
  return { section: "containers", id, tab };
}

function hashFor(route: Route): string {
  if (!route.id) return `#/${route.section}`;
  if (route.section === "containers") {
    return `#/containers/${encodeURIComponent(route.id)}/${encodeURIComponent(route.tab ?? "resumen")}`;
  }
  return `#/${route.section}/${encodeURIComponent(route.id)}`;
}

function normalizePath(path: string): string {
  const withHash = path.startsWith("#") ? path : `#${path.startsWith("/") ? "" : "/"}${path}`;
  if (parseHash(withHash)) return withHash;
  const raw = withHash.slice(1).split("/").filter(Boolean)[0];
  return raw && isRouteSection(raw) ? `#/${raw}` : defaultHash;
}

function replaceHash(hash: string): void {
  if (typeof window === "undefined") return;
  if (window.location.hash === hash) return;
  window.history.replaceState(null, "", `${window.location.pathname}${window.location.search}${hash}`);
}

function currentRoute(): Route {
  if (typeof window === "undefined") return defaultRoute;
  const parsed = parseHash(window.location.hash);
  if (parsed) return parsed;
  replaceHash(defaultHash);
  return defaultRoute;
}

let route = $state<Route>(currentRoute());

function onHashChange(): void {
  const parsed = parseHash(window.location.hash);
  if (!parsed) {
    replaceHash(defaultHash);
    route = defaultRoute;
    return;
  }
  route = parsed;
}

if (typeof window !== "undefined") {
  window.addEventListener("hashchange", onHashChange);
}

function navigate(path: string): void {
  if (typeof window === "undefined") return;
  const hash = normalizePath(path);
  const parsed = parseHash(hash);
  if (!parsed) return;

  if (window.location.hash !== hash) {
    window.location.hash = hash;
  }
  route = parsed;
}

function back(): void {
  const fallback = `#/${route.section}`;
  if (typeof window === "undefined") return;
  if (window.history.length > 1) {
    window.history.back();
  } else {
    navigate(fallback);
  }
}

export const router = {
  get route(): Route {
    return route;
  },
  get isDetail(): boolean {
    return route.id !== null;
  },
  navigate,
  back,
  hashFor,
};

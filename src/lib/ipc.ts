import type { AppConfig, DiscoverRelease, DiscoverRepo, DownloadProgress, RepoWatchers, ScanStatus, Tool } from "./types";

type InvokeFn = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;

function tauriInvoke(): InvokeFn | null {
  const w = window as unknown as { __TAURI_INTERNALS__?: { invoke?: InvokeFn }; __TAURI__?: { core?: { invoke?: InvokeFn } } };
  const fn = w.__TAURI_INTERNALS__?.invoke || w.__TAURI__?.core?.invoke;
  return typeof fn === "function" ? fn : null;
}

export class IpcError extends Error {
  status?: number;
  constructor(message: string, status?: number) {
    super(message);
    this.status = status;
  }
}

async function apiFetch(path: string, opts?: RequestInit) {
  const res = await fetch(path, opts);
  const text = await res.text();
  let data: unknown = text;
  try {
    data = text ? JSON.parse(text) : null;
  } catch {
    data = text;
  }
  if (!res.ok) {
    let msg = text || res.statusText;
    if (data && typeof data === "object" && "error" in data) {
      msg = String((data as { error: unknown }).error);
    }
    throw new IpcError(msg, res.status);
  }
  return data;
}

async function httpInvoke(cmd: string, args: Record<string, unknown> = {}) {
  const json = (path: string, opts?: RequestInit) => apiFetch(path, opts);
  switch (cmd) {
    case "list_tools":
      return json(`/api/tools?q=${encodeURIComponent(String(args.q || ""))}&filter=${encodeURIComponent(String(args.filter || "all"))}`);
    case "get_status":
      return json("/api/status");
    case "get_config":
      return json("/api/config");
    case "save_config":
      return json("/api/config", { method: "PUT", headers: { "Content-Type": "application/json" }, body: JSON.stringify(args.config) });
    case "scan_now":
      return json("/api/scan", { method: "POST" });
    case "launch_tool":
      return json("/api/launch", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id, confirm: !!args.confirm }) });
    case "pin_tool": {
      const r = (await json("/api/pin", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) })) as { path?: string };
      return r.path || r;
    }
    case "set_favorite":
      return json("/api/favorite", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id, favorite: args.favorite }) });
    case "set_trusted":
      return json("/api/trust", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id, trusted: args.trusted }) });
    case "forget_tool":
      return json("/api/forget", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_folder":
      return json("/api/open-folder", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_readme":
      return json("/api/open-readme", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_github":
      return json("/api/open-github", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_github_page":
      return json("/api/open-github-page", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ owner: args.owner, repo: args.repo, page: args.page || "view" }) });
    case "open_editor":
      return json("/api/open-editor", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "check_updates": {
      const r = (await json("/api/check-updates", { method: "POST" })) as { marked?: number } | number;
      return typeof r === "number" ? r : r?.marked;
    }
    case "set_launch_opts":
      return json("/api/launch-opts", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id, working_dir: args.working_dir, env_vars: args.env_vars }) });
    case "tool_icon":
      return `/api/icon?id=${encodeURIComponent(String(args.id || ""))}`;
    case "discover_search":
      return json(`/api/discover?q=${encodeURIComponent(String(args.q || ""))}&category=${encodeURIComponent(String(args.category || "all"))}`);
    case "discover_trending":
      return json(`/api/discover/trending?category=${encodeURIComponent(String(args.category || "all"))}`);
    case "discover_watchers":
      return json(`/api/discover/watchers?repos=${encodeURIComponent(((args.repos as string[]) || []).join(","))}`);
    case "discover_icon":
      return `/api/discover/icon?owner=${encodeURIComponent(String(args.owner || ""))}&url=${encodeURIComponent(String(args.url || ""))}`;
    case "discover_assets":
      return json(`/api/discover/assets?owner=${encodeURIComponent(String(args.owner || ""))}&repo=${encodeURIComponent(String(args.repo || ""))}`);
    case "start_download":
      return json("/api/discover/download", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ url: args.url, filename: args.filename, owner: args.owner, repo: args.repo, description: args.description || null, extract: !!args.extract }) });
    case "download_progress":
      return json("/api/discover/progress");
    case "cancel_download":
      return json("/api/discover/cancel", { method: "POST" });
    default:
      throw new IpcError(`unknown command ${cmd}`);
  }
}

export async function invokeCmd<T = unknown>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  const invoke = tauriInvoke();
  if (invoke) {
    try {
      return (await invoke(cmd, args)) as T;
    } catch (e) {
      const msg = typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
      const err = new IpcError(msg);
      if (msg.indexOf("untrusted:") === 0 || msg.indexOf("confirmation") !== -1) err.status = 403;
      if (msg === "unknown tool") err.status = 404;
      if (msg.toLowerCase().indexOf("rate limit") !== -1) err.status = 429;
      throw err;
    }
  }
  return httpInvoke(cmd, args) as Promise<T>;
}

export const ipc = {
  listTools: (q: string, filter: string) => invokeCmd<Tool[]>("list_tools", { q, filter }),
  getStatus: () => invokeCmd<ScanStatus>("get_status"),
  getConfig: () => invokeCmd<AppConfig>("get_config"),
  saveConfig: (config: AppConfig) => invokeCmd("save_config", { config }),
  scanNow: () => invokeCmd("scan_now"),
  launchTool: (id: string, confirm: boolean) => invokeCmd("launch_tool", { id, confirm }),
  pinTool: (id: string) => invokeCmd<string>("pin_tool", { id }),
  setFavorite: (id: string, favorite?: boolean) => invokeCmd("set_favorite", { id, favorite }),
  setTrusted: (id: string, trusted: boolean) => invokeCmd("set_trusted", { id, trusted }),
  forgetTool: (id: string) => invokeCmd("forget_tool", { id }),
  openFolder: (id: string) => invokeCmd("open_folder", { id }),
  openReadme: (id: string) => invokeCmd("open_readme", { id }),
  openGithub: (id: string) => invokeCmd("open_github", { id }),
  openGithubPage: (owner: string, repo: string, page = "view") =>
    invokeCmd("open_github_page", { owner, repo, page }),
  openEditor: (id: string) => invokeCmd("open_editor", { id }),
  checkUpdates: () => invokeCmd<number>("check_updates"),
  setLaunchOpts: (id: string, working_dir: string | null, env_vars: Record<string, string>) =>
    invokeCmd("set_launch_opts", { id, working_dir, env_vars }),
  toolIcon: (id: string) => invokeCmd<string>("tool_icon", { id }),
  discoverIcon: (owner: string, url: string) => invokeCmd<string>("discover_icon", { owner, url }),
  discoverSearch: (q: string, category: string) => invokeCmd<DiscoverRepo[]>("discover_search", { q, category }),
  discoverTrending: (category: string) => invokeCmd<DiscoverRepo[]>("discover_trending", { category }),
  discoverWatchers: (repos: string[]) => invokeCmd<RepoWatchers[]>("discover_watchers", { repos }),
  discoverAssets: (owner: string, repo: string) => invokeCmd<DiscoverRelease>("discover_assets", { owner, repo }),
  startDownload: (args: Record<string, unknown>) => invokeCmd("start_download", args),
  downloadProgress: () => invokeCmd<DownloadProgress>("download_progress"),
  cancelDownload: () => invokeCmd("cancel_download"),
};

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Circle,
  Compass,
  Copy,
  FileText,
  Folder,
  GitFork,
  Github,
  Grid3x3,
  List as ListIcon,
  Loader2,
  Moon,
  Play,
  RefreshCw,
  Search,
  Settings as SettingsIcon,
  Shield,
  Star,
  Sun,
  Terminal,
  AppWindow,
  Wrench,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { ToolIcon } from "@/components/ToolIcon";
import { ipc, IpcError } from "@/lib/ipc";
import { actionPreview, cleanDesc, compactNumber, downloadPercent, formatBytes, planStatus, runtimeInstallCommand, statusLabel } from "@/lib/text";
import { applyAccent, applySkin, applyTheme, cycleTheme, persistView, readAccent, readSkin, readTheme, readView } from "@/lib/theme";
import { ACCENTS, RUNTIME_LABEL, SKINS, type AppConfig, type DiscoverRepo, type DownloadProgress, type ScanStatus, type Tool } from "@/lib/types";
import { cn } from "@/lib/utils";
import gitdockLogo from "@/assets/gitdock-logo.png";
import { REPLAY_INTRO_EVENT, prefersReducedMotion } from "@/components/IntroOverlay";

const BUILD = "0.3.0";

type Pane = "grid" | "discover" | "settings";
type Filter = "all" | "ready" | "cli" | "gui" | "repos" | "needs-setup" | "docs" | "untrusted" | "favorites";

const FILTERS: { id: Filter; label: string; icon: typeof Grid3x3 }[] = [
  { id: "all", label: "All", icon: Grid3x3 },
  { id: "ready", label: "Ready", icon: Circle },
  { id: "cli", label: "CLI", icon: Terminal },
  { id: "gui", label: "GUI", icon: AppWindow },
  { id: "repos", label: "Repos", icon: Github },
  { id: "needs-setup", label: "Needs Setup", icon: Wrench },
  { id: "docs", label: "Docs", icon: FileText },
  { id: "untrusted", label: "Untrusted", icon: Shield },
  { id: "favorites", label: "Favorites", icon: Star },
];

function runtimeLabel(tool: Tool) {
  const key = (tool.runtime || "").toLowerCase();
  return RUNTIME_LABEL[key] || (tool.launch_mode === "terminal" ? "CLI" : tool.kind);
}

function emptyConfig(): AppConfig {
  return {
    scan_roots: [],
    include_unknown_executables: false,
    github_metadata: false,
    github_only: true,
    include_other_git: false,
    include_local_apps: false,
    theme: "system",
    accent: "terracotta",
    skin: "paper",
    watch: false,
    bind: "127.0.0.1:4781",
    github_token: "",
  };
}

export default function App() {
  const [tools, setTools] = useState<Tool[]>([]);
  const [allTools, setAllTools] = useState<Tool[]>([]);
  const [filter, setFilter] = useState<Filter>("all");
  const [query, setQuery] = useState("");
  const [pane, setPane] = useState<Pane>("grid");
  const [view, setView] = useState<"grid" | "list">(readView());
  const [selected, setSelected] = useState<Tool | null>(null);
  const [status, setStatus] = useState<ScanStatus>({ status: "idle", message: "Ready", found: 0 });
  const [config, setConfig] = useState<AppConfig>(emptyConfig());
  const [theme, setTheme] = useState(readTheme());
  const [accent, setAccent] = useState(readAccent());
  const [skin, setSkin] = useState(readSkin());
  const [error, setError] = useState("");
  const [toasts, setToasts] = useState<{ id: number; text: string; out?: boolean }[]>([]);
  const [pending, setPending] = useState<Tool | null>(null);
  const [palette, setPalette] = useState(false);
  const [paletteQ, setPaletteQ] = useState("");
  const [discoverQ, setDiscoverQ] = useState("");
  const [discoverHits, setDiscoverHits] = useState<DiscoverRepo[]>([]);
  const [selectedDiscover, setSelectedDiscover] = useState<DiscoverRepo | null>(null);
  const [slideIn, setSlideIn] = useState(false);
  const [discoverChip, setDiscoverChip] = useState("all");
  const [discoverBusy, setDiscoverBusy] = useState(false);
  const [discoverTried, setDiscoverTried] = useState(false);
  const [discoverSlow, setDiscoverSlow] = useState(false);
  const [rateText, setRateText] = useState("");
  const [dl, setDl] = useState<DownloadProgress | null>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; tool: Tool } | null>(null);
  const toastId = useRef(0);
  const searchRef = useRef<HTMLInputElement>(null);
  const discoverSeq = useRef(0);

  const toast = useCallback((text: string) => {
    const id = ++toastId.current;
    setToasts((t) => [...t, { id, text }]);
    window.setTimeout(() => {
      setToasts((t) => t.map((x) => (x.id === id ? { ...x, out: true } : x)));
      window.setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 180);
    }, 2800);
  }, []);

  const showError = useCallback((msg: string) => setError(msg), []);

  const loadTools = useCallback(async () => {
    try {
      const [shown, all] = await Promise.all([
        ipc.listTools(query, filter),
        ipc.listTools("", "all"),
      ]);
      setTools(Array.isArray(shown) ? shown : []);
      setAllTools(Array.isArray(all) ? all : []);
    } catch (e) {
      showError((e as Error).message);
    }
  }, [filter, query, showError]);

  const loadStatus = useCallback(async () => {
    try {
      const s = await ipc.getStatus();
      setStatus(s);
      if (s.error) setError(s.error);
      return s;
    } catch (e) {
      showError((e as Error).message);
      return null;
    }
  }, [showError]);

  const pollUntilIdle = useCallback(async () => {
    for (let i = 0; i < 120; i += 1) {
      const s = await loadStatus();
      await loadTools();
      if (!s || s.status !== "scanning") break;
      await new Promise((r) => setTimeout(r, 400));
    }
  }, [loadStatus, loadTools]);

  useEffect(() => {
    applyTheme(theme);
  }, [theme]);
  useEffect(() => {
    applyAccent(accent);
  }, [accent]);
  useEffect(() => {
    applySkin(skin);
  }, [skin]);

  useEffect(() => {
    (async () => {
      try {
        const cfg = await ipc.getConfig();
        setConfig(cfg);
        if (cfg.theme) setTheme(cfg.theme);
        if (cfg.accent) setAccent(cfg.accent);
        if (cfg.skin) setSkin(cfg.skin);
      } catch (e) {
        showError((e as Error).message);
      }
      await loadTools();
      const s = await loadStatus();
      if (s?.status === "scanning") {
        await pollUntilIdle();
        return;
      }
      if (!s?.found) {
        try {
          await ipc.scanNow();
          await pollUntilIdle();
        } catch (e) {
          showError((e as Error).message);
        }
      }
    })();
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    loadTools();
  }, [loadTools]);

  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key === "/" && document.activeElement?.tagName !== "INPUT" && document.activeElement?.tagName !== "TEXTAREA") {
        ev.preventDefault();
        searchRef.current?.focus();
      }
      if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === "k") {
        ev.preventDefault();
        setPalette(true);
      }
      if (ev.key === "Enter" && document.activeElement?.tagName !== "INPUT" && document.activeElement?.tagName !== "TEXTAREA") {
        if (selected) {
          ev.preventDefault();
          tryLaunch(selected);
        }
      }
      if (ev.key === "Escape") {
        setPalette(false);
        setMenu(null);
        setSelected(null);
        setSelectedDiscover(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [selected]); // eslint-disable-line react-hooks/exhaustive-deps

  const counts = useMemo(() => {
    const list = allTools;
    return {
      all: list.length,
      ready: list.filter((t) => planStatus(t) === "ready").length,
      cli: list.filter((t) => t.role === "cli" || (!t.role && t.launch_mode === "terminal")).length,
      gui: list.filter((t) => t.role === "gui" || t.role === "game" || (!t.role && t.launch_mode === "gui" && t.intent !== "docs-only")).length,
      repos: list.filter((t) => t.kind === "repo").length,
      "needs-setup": list.filter((t) => planStatus(t) === "missing-runtime").length,
      docs: list.filter((t) => t.role === "docs" || t.intent === "docs-only" || (t.tags || []).includes("docs-only")).length,
      untrusted: list.filter((t) => !t.trusted).length,
      favorites: list.filter((t) => t.favorite).length,
    } as Record<string, number>;
  }, [allTools]);

  async function rescan() {
    try {
      await ipc.scanNow();
      toast("Scanning…");
      await pollUntilIdle();
    } catch (e) {
      showError((e as Error).message);
    }
  }

  const detailWanted = (pane === "grid" && !!selected) || (pane === "discover" && !!selectedDiscover);
  useEffect(() => {
    if (detailWanted) {
      const id = window.requestAnimationFrame(() => {
        window.requestAnimationFrame(() => setSlideIn(true));
      });
      return () => window.cancelAnimationFrame(id);
    }
    setSlideIn(false);
  }, [detailWanted]);

  useEffect(() => {
    const active = dl && !["idle", "done", "error", "cancelled"].includes(dl.status || "");
    if (!active) return;
    const id = window.setInterval(() => {
      ipc.downloadProgress().then(setDl).catch(() => {});
    }, 200);
    return () => window.clearInterval(id);
  }, [dl?.status]);

  async function tryLaunch(tool: Tool) {
    try {
      await ipc.launchTool(tool.id, false);
      toast(`Started ${tool.name}`);
    } catch (err) {
      const e = err as IpcError;
      if (e.status === 403) {
        setPending(tool);
        return;
      }
      showError(e.message);
    }
  }

  async function confirmLaunch() {
    if (!pending) return;
    try {
      await ipc.launchTool(pending.id, true);
      toast(`Trusted and launched ${pending.name}`);
      setPending(null);
      await loadTools();
    } catch (e) {
      showError((e as Error).message);
    }
  }

  function setViewMode(v: "grid" | "list") {
    setView(v);
    persistView(v);
  }

  function toggleTheme() {
    const next = cycleTheme(theme);
    setTheme(next);
    setConfig((c) => ({ ...c, theme: next }));
  }

  async function saveSettings() {
    try {
      const next = { ...config, theme, accent, skin };
      await ipc.saveConfig(next);
      toast("Saved");
      setPane("grid");
      await rescan();
    } catch (e) {
      showError((e as Error).message);
    }
  }

  async function runDiscover(ev?: React.FormEvent, chip?: string) {
    ev?.preventDefault();
    const cat = chip || discoverChip;
    if (chip) setDiscoverChip(chip);
    setRateText("");
    setError("");
    if (!discoverQ.trim()) {
      showError("Enter a search query");
      return;
    }
    const started = Date.now();
    const seq = ++discoverSeq.current;
    setDiscoverBusy(true);
    setDiscoverSlow(false);
    setDiscoverHits([]);
    setSelectedDiscover(null);
    const slowTimer = window.setTimeout(() => setDiscoverSlow(true), 8000);
    try {
      const rows = await ipc.discoverSearch(discoverQ, cat);
      const reduce = typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      const wait = 560 - (Date.now() - started);
      if (!reduce && wait > 0) await new Promise((r) => setTimeout(r, wait));
      if (seq !== discoverSeq.current) return;
      setDiscoverHits(Array.isArray(rows) ? rows : []);
      setDiscoverTried(true);
    } catch (e) {
      if (seq !== discoverSeq.current) return;
      const err = e as IpcError;
      setDiscoverHits([]);
      setDiscoverTried(true);
      if (err.status === 429) setRateText(err.message);
      else showError(err.message);
    } finally {
      window.clearTimeout(slowTimer);
      if (seq === discoverSeq.current) {
        setDiscoverBusy(false);
        setDiscoverSlow(false);
      }
    }
  }

  async function installRepo(repo: DiscoverRepo) {
    try {
      await ipc.startDownload({
        url: `https://github.com/${repo.owner}/${repo.repo}.git`,
        filename: repo.repo,
        owner: repo.owner,
        repo: repo.repo,
        description: repo.description,
        extract: false,
      });
      toast("Cloning…");
      // No fixed poll cap: a big clone can take longer than any guess. Stop on a
      // terminal status, or when progress has frozen for 5 minutes or polls keep failing.
      let lastKey = "";
      let lastChange = Date.now();
      let failures = 0;
      for (;;) {
        try {
          const p = await ipc.downloadProgress();
          failures = 0;
          setDl(p);
          if (p.status === "done" || p.status === "error" || p.status === "cancelled") break;
          const key = `${p.status}:${p.bytes}:${p.message}`;
          if (key !== lastKey) {
            lastKey = key;
            lastChange = Date.now();
          } else if (Date.now() - lastChange > 5 * 60_000) {
            showError("The download stopped responding. Cancel it and try again.");
            break;
          }
        } catch {
          failures += 1;
          if (failures >= 10) {
            showError("Lost contact with the download. Check the download folder, then retry.");
            break;
          }
        }
        await new Promise((r) => setTimeout(r, 200));
      }
      await loadTools();
    } catch (e) {
      showError((e as Error).message);
    }
  }

  const scanning = status.status === "scanning";

  return (
    <div className="flex h-full bg-[var(--bg)] text-[var(--text)]">
      <aside className="flex w-[var(--sidebar-w)] shrink-0 flex-col border-r border-[var(--border)] bg-[var(--sidebar)]">
        <div className="flex items-center gap-3 px-4 py-4">
          <img src={gitdockLogo} alt="GitDock" className="h-12 w-12 rounded-[22%] shadow-sm" />
          <div>
            <div className="font-semibold tracking-tight">GitDock</div>
            <div className="text-[11px] text-[var(--muted)]">v{BUILD} · Local GitHub tools</div>
          </div>
        </div>
        <nav className="flex flex-1 flex-col gap-1 overflow-auto px-2">
          {FILTERS.map((f) => {
            const Icon = f.icon;
            return (
              <button
                key={f.id}
                type="button"
                className={cn(
                  "nav-btn flex w-full items-center gap-2 rounded-gd px-3 py-2 text-left text-sm",
                  pane === "grid" && filter === f.id ? "bg-[var(--accent-soft)]" : "hover:bg-[var(--hover)]",
                )}
                onClick={() => {
                  setFilter(f.id);
                  setPane("grid");
                  setSelectedDiscover(null);
                }}
              >
                <Icon className="h-4 w-4" />
                {f.label}
                <span className="ml-auto rounded-full border border-[var(--border)] px-2 text-[11px] text-[var(--muted)]">
                  {counts[f.id] ?? 0}
                </span>
              </button>
            );
          })}
          <button
            type="button"
            className={cn("nav-btn flex w-full items-center gap-2 rounded-gd px-3 py-2 text-left text-sm", pane === "discover" && "bg-[var(--accent-soft)]")}
            onClick={() => { setPane("discover"); setSelected(null); setSelectedDiscover(null); }}
          >
            <Compass className="h-4 w-4" /> Discover
          </button>
          <button
            type="button"
            className={cn("nav-btn flex w-full items-center gap-2 rounded-gd px-3 py-2 text-left text-sm", pane === "settings" && "bg-[var(--accent-soft)]")}
            onClick={() => { setPane("settings"); setSelected(null); setSelectedDiscover(null); }}
          >
            <SettingsIcon className="h-4 w-4" /> Settings
          </button>
        </nav>
        <div className="flex flex-col gap-1 p-2">
          <Button variant="ghost" onClick={toggleTheme}>
            {theme === "light" ? <Moon className="h-4 w-4" /> : <Sun className="h-4 w-4" />} Theme
          </Button>
          <Button
            variant="ghost"
            onClick={async () => {
              try {
                const n = await ipc.checkUpdates();
                toast(n ? `Needs update: ${n} tools` : "No git updates found");
                await loadTools();
              } catch (e) {
                showError((e as Error).message);
              }
            }}
          >
            <RefreshCw className="h-4 w-4" /> Check updates
          </Button>
        </div>
      </aside>

      <section className="flex min-w-0 flex-1 flex-col">
        <header className="flex h-[var(--top)] items-center gap-2 border-b border-[var(--border)] px-3">
          <label className="relative flex min-w-0 flex-1 items-center">
            <Search className="absolute left-2 h-4 w-4 text-[var(--muted)]" />
            <Input
              ref={searchRef}
              className="pl-8 pr-8"
              placeholder={pane === "discover" ? "Search GitHub repositories" : "Search name, owner, runtime, description"}
              value={pane === "discover" ? discoverQ : query}
              onChange={(e) => (pane === "discover" ? setDiscoverQ(e.target.value) : setQuery(e.target.value))}
              onKeyDown={(e) => {
                if (e.key === "Enter" && pane === "discover") {
                  e.preventDefault();
                  void runDiscover();
                }
              }}
            />
            {pane === "discover" && discoverBusy ? <Loader2 className="absolute right-2 h-4 w-4 spin text-[var(--accent)]" /> : null}
          </label>
          <div className="flex items-center gap-2 text-xs text-[var(--muted)]">
            <span className={cn("h-2 w-2 rounded-full bg-[var(--ok)]", scanning && "dot-pulse bg-[var(--muted)]")} />
            {status.message}
            {scanning && (status.repos_found || status.dirs_visited)
              ? ` · ${status.repos_found ?? 0} repos · ${status.dirs_visited ?? 0} dirs`
              : ""}
          </div>
          <Button
            variant={config.github_only ? "ghost" : "outline"}
            size="sm"
            onClick={async () => {
              const next = { ...config, github_only: !config.github_only };
              setConfig(next);
              try {
                await ipc.saveConfig(next);
                await rescan();
              } catch (e) {
                showError((e as Error).message);
              }
            }}
          >
            Local
          </Button>
          <div className="flex rounded-gd border border-[var(--border)]">
            <Button variant={view === "grid" ? "ghost" : "ghost"} size="sm" className={view === "grid" ? "bg-[var(--hover)]" : ""} onClick={() => setViewMode("grid")}>
              <Grid3x3 className="h-4 w-4" /> Grid
            </Button>
            <Button variant="ghost" size="sm" className={view === "list" ? "bg-[var(--hover)]" : ""} onClick={() => setViewMode("list")}>
              <ListIcon className="h-4 w-4" /> List
            </Button>
          </div>
          <Button onClick={rescan} disabled={scanning}>
            <RefreshCw className={cn("h-4 w-4", scanning && "spin")} /> Rescan
          </Button>
        </header>

        {error ? (
          <div className="banner-in flex items-center justify-between bg-[var(--accent-soft)] px-4 py-2 text-sm">
            <span>{error}</span>
            <Button variant="ghost" size="sm" onClick={() => setError("")}>Dismiss</Button>
          </div>
        ) : null}

        <div className="relative min-h-0 flex-1 overflow-hidden">
          <div className="flex h-full min-h-0">
            <div className="min-h-0 min-w-0 flex-1 overflow-auto p-4">
          {pane === "grid" && (
            <div key="grid" className="pane-in">
              {!tools.length ? (
                <Empty status={status} scanning={scanning} githubOnly={config.github_only} onSettings={() => setPane("settings")} onRescan={rescan} />
              ) : view === "list" ? (
                <div className="flex flex-col gap-2">
                  {tools.map((tool, i) => (
                    <article
                      key={tool.id}
                      style={{ ["--stagger" as string]: i }}
                      className={cn("card-lift rise-in flex cursor-pointer items-center gap-3 rounded-gd border border-[var(--border)] bg-[var(--card)] p-3", selected?.id === tool.id && "is-selected")}
                      onClick={() => setSelected(tool)}
                      onDoubleClick={() => tryLaunch(tool)}
                      onContextMenu={(e) => {
                        e.preventDefault();
                        setSelected(tool);
                        setMenu({ x: e.clientX, y: e.clientY, tool });
                      }}
                    >
                      <ToolIcon tool={tool} size="36px" />
                      <div className="min-w-0 flex-1">
                        <div className="flex items-center gap-2">
                          <div className="font-medium">{tool.name}</div>
                          <RuntimePill tool={tool} />
                          {tool.missing_on_disk ? <Badge>missing</Badge> : null}
                          {(tool.tags || []).includes("remote-mismatch") ? <Badge>remote changed</Badge> : null}
                        </div>
                        <div className="truncate text-xs text-[var(--muted)]">{tool.github_owner && tool.github_repo ? `${tool.github_owner}/${tool.github_repo}` : tool.path}</div>
                        <div className="truncate font-mono text-[11px] text-[var(--muted)]">{actionPreview(tool)}</div>
                      </div>
                      <div className="flex shrink-0 gap-1" onClick={(e) => e.stopPropagation()}>
                        <Button size="sm" onClick={() => tryLaunch(tool)}><Play className="h-3.5 w-3.5" />Start</Button>
                        {tool.github_owner && tool.github_repo ? (
                          <Button size="sm" variant="ghost" onClick={() => void ipc.openGithubPage(tool.github_owner!, tool.github_repo!, "fork")}><GitFork className="h-3.5 w-3.5" />Fork</Button>
                        ) : null}
                      </div>
                    </article>
                  ))}
                </div>
              ) : (
                <div className="grid grid-cols-[repeat(auto-fill,minmax(248px,1fr))] gap-4">
                  {tools.map((tool, i) => {
                    const blurb = cleanDesc(tool.description) || actionPreview(tool);
                    const st = planStatus(tool);
                    return (
                      <article
                        key={tool.id}
                        style={{ ["--stagger" as string]: i }}
                        title="Click for details · double-click to launch"
                        className={cn("card-lift skin-card rise-in flex cursor-pointer flex-col gap-2.5 border border-[var(--border)] bg-[var(--card)]", selected?.id === tool.id && "is-selected")}
                        onClick={() => setSelected(tool)}
                        onDoubleClick={() => tryLaunch(tool)}
                        onContextMenu={(e) => {
                          e.preventDefault();
                          setSelected(tool);
                          setMenu({ x: e.clientX, y: e.clientY, tool });
                        }}
                      >
                        <div className="flex items-start justify-between gap-2">
                          <ToolIcon tool={tool} />
                          <RuntimePill tool={tool} />
                        </div>
                        <div className="flex items-center gap-2 font-medium leading-tight">
                          <span>{tool.name}</span>
                          {tool.missing_on_disk ? <Badge>missing</Badge> : null}
                          {(tool.tags || []).includes("remote-mismatch") ? <Badge>remote changed</Badge> : null}
                        </div>
                        <div className="text-xs text-[var(--muted)]">
                          {tool.github_owner && tool.github_repo ? `${tool.github_owner}/${tool.github_repo}` : tool.path}
                        </div>
                        <div className="mt-1 min-h-[2.5em] text-sm leading-snug text-[var(--text)] line-clamp-2">{blurb || "No description."}</div>
                        <div className="mt-auto flex flex-wrap items-center gap-2">
                          <Button
                            size="sm"
                            onClick={(e) => {
                              e.stopPropagation();
                              void tryLaunch(tool);
                            }}
                          >
                            <Play className="h-3.5 w-3.5" />Start
                          </Button>
                          {tool.github_owner && tool.github_repo ? (
                            <Button
                              size="sm"
                              variant="ghost"
                              onClick={(e) => {
                                e.stopPropagation();
                                void ipc.openGithubPage(tool.github_owner!, tool.github_repo!, "fork");
                              }}
                            >
                              <GitFork className="h-3.5 w-3.5" />Fork
                            </Button>
                          ) : null}
                          <div className="min-w-0 flex-1 truncate font-mono text-[11px] text-[var(--muted)]">{actionPreview(tool)}</div>
                          <button
                            type="button"
                            className={cn("text-sm", tool.favorite ? "text-[var(--accent)]" : "text-[var(--muted)]")}
                            title="Favorite"
                            onClick={async (e) => {
                              e.stopPropagation();
                              await ipc.setFavorite(tool.id);
                              await loadTools();
                            }}
                          >
                            ★
                          </button>
                          <button
                            type="button"
                            className={cn("text-[11px]", tool.trusted ? "text-[var(--ok)]" : "text-[var(--danger)]")}
                            title={tool.trusted ? "Trusted" : "Untrusted"}
                            onClick={async (e) => {
                              e.stopPropagation();
                              await ipc.setTrusted(tool.id, !tool.trusted);
                              await loadTools();
                            }}
                          >
                            {tool.trusted ? "Trust" : "Untrusted"}
                          </button>
                          <span className="sr-only">{statusLabel(st)}</span>
                        </div>
                      </article>
                    );
                  })}
                </div>
              )}
            </div>
          )}

          {pane === "discover" && (
            <div key="discover" className="pane-in">
              <h2 className="text-2xl font-semibold tracking-tight">Discover</h2>
              <p className="mt-1 text-sm text-[var(--muted)]">
                Search public GitHub repositories. Install runs <span className="font-mono">git clone</span> into your Downloads folder (or home, or the folder in Settings). Nothing is launched automatically. Scanning stays offline.
              </p>
              <form className="mt-4 flex gap-2" onSubmit={runDiscover}>
                <Input
                  value={discoverQ}
                  onChange={(e) => setDiscoverQ(e.target.value)}
                  placeholder="Search GitHub repositories"
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      void runDiscover();
                    }
                  }}
                />
                <Button type="submit" disabled={discoverBusy}>
                  {discoverBusy ? <Loader2 className="h-4 w-4 spin" /> : <Search className="h-4 w-4" />}
                  {discoverBusy ? "Searching" : "Search"}
                </Button>
              </form>
              <div className="mt-3 flex gap-2">
                {[
                  { id: "all", label: "All" },
                  { id: "cli", label: "CLI" },
                  { id: "appimages", label: "AppImages" },
                  { id: "utilities", label: "Utilities" },
                ].map((c) => (
                  <Button
                    key={c.id}
                    size="sm"
                    variant={discoverChip === c.id ? "default" : "ghost"}
                    onClick={() => {
                      if (discoverQ.trim()) void runDiscover(undefined, c.id);
                      else setDiscoverChip(c.id);
                    }}
                  >
                    {c.label}
                  </Button>
                ))}
              </div>
              {rateText ? <div className="banner-in mt-3 rounded-gd bg-[var(--accent-soft)] p-2 text-sm">{rateText}</div> : null}
              <DownloadBar progress={dl} onCancel={() => ipc.cancelDownload()} />
              {discoverBusy ? (
                <div className="mt-4" aria-busy="true" aria-live="polite">
                  <div className="mb-3 flex items-center gap-2 text-sm text-[var(--muted)]">
                    <Loader2 className="h-4 w-4 spin text-[var(--accent)]" />
                    Searching GitHub…
                    {discoverSlow ? " Still waiting. GitHub or your network is slow; it will fail with a message if it can't connect." : null}
                  </div>
                  <div className="grid grid-cols-[repeat(auto-fill,minmax(248px,1fr))] gap-4">
                    {Array.from({ length: 8 }).map((_, i) => (
                      <div key={i} className="skeleton skin-card" style={{ ["--stagger" as string]: i }}>
                        <div className="skeleton-icon" />
                        <div className="skeleton-line w-2/3" />
                        <div className="skeleton-line w-1/2" />
                        <div className="skeleton-line w-full" />
                        <div className="skeleton-line w-1/3" />
                      </div>
                    ))}
                  </div>
                </div>
              ) : null}
              {!discoverBusy && discoverTried && !discoverHits.length ? (
                <p className="mt-8 text-sm text-[var(--muted)]">No repositories matched. Try another query, or add a GitHub token in Settings if GitHub rate-limits you.</p>
              ) : null}
              {!discoverBusy ? (
              <div className="mt-4 grid grid-cols-[repeat(auto-fill,minmax(248px,1fr))] gap-4">
                {discoverHits.map((repo, i) => {
                  const blurb = cleanDesc(repo.description, 120);
                  const local = allTools.find((t) => t.github_owner === repo.owner && t.github_repo === repo.repo);
                  return (
                    <article
                      key={`${repo.owner}/${repo.repo}`}
                      style={{ ["--stagger" as string]: i }}
                      className={cn(
                        "card-lift skin-card rise-in flex cursor-pointer flex-col border border-[var(--border)] bg-[var(--card)]",
                        selectedDiscover?.owner === repo.owner && selectedDiscover?.repo === repo.repo && "is-selected",
                      )}
                      onClick={() => setSelectedDiscover(repo)}
                    >
                      <div className="flex items-start justify-between gap-2">
                        <ToolIcon
                          tool={local ? { id: local.id, name: local.name, icon_path: local.icon_path, runtime: local.runtime } : { id: "", name: repo.repo, icon_path: null }}
                          kind={repo.language}
                          avatarUrl={local?.icon_path ? null : repo.avatar_url}
                          avatarOwner={repo.owner}
                        />
                        {repo.language ? <span className="rounded-full bg-[var(--hover)] px-2 py-0.5 text-[11px] text-[var(--muted)]">{repo.language}</span> : null}
                      </div>
                      <div className="mt-3 font-medium leading-tight tracking-tight">{repo.repo}</div>
                      <div className="truncate text-xs text-[var(--muted)]">{repo.owner}/{repo.repo}</div>
                      <p className="mt-1 min-h-[2.5em] text-sm leading-snug text-[var(--text)] line-clamp-2">
                        {blurb || "No description on GitHub."}
                      </p>
                      <div className="mt-auto flex flex-wrap items-center gap-2 pt-2 text-xs text-[var(--muted)]">
                        <span>★ {compactNumber(repo.stars ?? 0)}</span>
                        <span className="inline-flex items-center gap-1"><GitFork className="h-3 w-3" />{compactNumber(repo.forks ?? 0)}</span>
                      </div>
                      <div className="mt-3 flex flex-wrap gap-2" onClick={(e) => e.stopPropagation()}>
                        <Button size="sm" onClick={() => void installRepo(repo)}>Clone</Button>
                        <Button size="sm" variant="ghost" onClick={() => void ipc.openGithubPage(repo.owner, repo.repo, "fork")}>
                          <GitFork className="h-3.5 w-3.5" />Fork
                        </Button>
                      </div>
                    </article>
                  );
                })}
              </div>
              ) : null}
            </div>
          )}

          {pane === "settings" && (
            <div key="settings" className="pane-in mx-auto max-w-[640px] p-2">
              <h2 className="text-2xl font-semibold">Settings</h2>
              <p className="mb-4 text-sm text-[var(--muted)]">Scan, GitHub, and appearance. Nothing is uploaded. Scanning never executes files.</p>
              <section className="rise-in mb-3 rounded-gd border border-[var(--border)] bg-[var(--card)] p-4" style={{ ["--stagger" as string]: 0 }}>
                <h4 className="mb-2 text-sm font-semibold">Scan</h4>
                <label className="block text-sm">
                  Scan roots (one path per line)
                  <Textarea rows={5} value={(config.scan_roots || []).join("\n")} onChange={(e) => setConfig({ ...config, scan_roots: e.target.value.split("\n").map((s) => s.trim()).filter(Boolean) })} />
                </label>
                <label className="mt-3 flex gap-2 text-sm"><input type="checkbox" checked={config.github_only} onChange={(e) => setConfig({ ...config, github_only: e.target.checked })} /> GitHub repos only</label>
                <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.include_other_git} onChange={(e) => setConfig({ ...config, include_other_git: e.target.checked })} /> Also index git with no GitHub remote</label>
                <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.include_local_apps} onChange={(e) => setConfig({ ...config, include_local_apps: e.target.checked })} /> Also index AppImages and desktop entries</label>
                <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.include_unknown_executables} onChange={(e) => setConfig({ ...config, include_unknown_executables: e.target.checked })} /> Include unknown executables in Downloads</label>
              </section>
              <section className="rise-in mb-3 rounded-gd border border-[var(--border)] bg-[var(--card)] p-4" style={{ ["--stagger" as string]: 1 }}>
                <h4 className="mb-2 text-sm font-semibold">GitHub</h4>
                <label className="block text-sm">Clone folder (git clone destination; default is Downloads or home)
                  <Input value={config.download_dir || ""} onChange={(e) => setConfig({ ...config, download_dir: e.target.value || null })} placeholder="Downloads or home" />
                </label>
                <label className="mt-2 block text-sm">GitHub token (optional, stored locally, never logged)
                  <Input type="password" autoComplete="off" value={config.github_token} onChange={(e) => setConfig({ ...config, github_token: e.target.value })} />
                </label>
                <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.github_metadata} onChange={(e) => setConfig({ ...config, github_metadata: e.target.checked })} /> Fetch GitHub descriptions (opt-in, no local paths sent)</label>
              </section>
              <section className="rise-in mb-3 rounded-gd border border-[var(--border)] bg-[var(--card)] p-4" style={{ ["--stagger" as string]: 2 }}>
                <h4 className="mb-2 text-sm font-semibold">Appearance</h4>
                <p className="mb-2 text-xs text-[var(--muted)]">Skin changes radius, type, and density — not only the accent hue.</p>
                <label className="mb-3 flex gap-2 text-sm"><input type="checkbox" checked={!!config.skip_intro} onChange={(e) => setConfig({ ...config, skip_intro: e.target.checked })} /> Skip startup animation</label>
                <Button variant="ghost" size="sm" className="mb-3" disabled={prefersReducedMotion()} title={prefersReducedMotion() ? "Reduced motion is on in your system settings, so the intro is skipped" : undefined} onClick={() => window.dispatchEvent(new Event(REPLAY_INTRO_EVENT))}>Preview intro</Button>
                <div className="mb-4 grid grid-cols-2 gap-2">
                  {SKINS.map((s) => (
                    <button
                      key={s.id}
                      type="button"
                      className={cn(
                        "rounded-gd border px-3 py-2 text-left text-sm transition-colors",
                        skin === s.id ? "border-[var(--accent)] bg-[var(--accent-soft)]" : "border-[var(--border)] hover:bg-[var(--hover)]",
                      )}
                      onClick={() => {
                        setSkin(s.id);
                        setConfig((c) => ({ ...c, skin: s.id }));
                        if (s.id === "night") {
                          setTheme("dark");
                          setConfig((c) => ({ ...c, skin: s.id, theme: "dark" }));
                        }
                      }}
                    >
                      <div className="font-medium">{s.label}</div>
                      <div className="text-[11px] text-[var(--muted)]">{s.hint}</div>
                    </button>
                  ))}
                </div>
                <div className="mb-2 text-xs text-[var(--muted)]">Accent</div>
                <div className="flex flex-wrap gap-2">
                  {ACCENTS.map((a) => (
                    <button
                      key={a}
                      type="button"
                      className={cn("h-7 w-7 rounded-full border-2", accent === a ? "border-[var(--text)]" : "border-[var(--border)]")}
                      style={{ background: a === "system" ? "conic-gradient(from 90deg, #c45c26, #1f6f8b, #2f6f4e, #b0892e, #6b4c7a, #4a5560)" : undefined }}
                      data-accent={a}
                      onClick={() => setAccent(a)}
                    />
                  ))}
                </div>
              </section>
              <div className="flex justify-end gap-2">
                <Button variant="ghost" onClick={() => setPane("grid")}>Back</Button>
                <Button onClick={saveSettings}>Save and rescan</Button>
              </div>
            </div>
          )}

            </div>
            <aside
              className={cn(
                "detail-aside h-full shrink-0 overflow-hidden border-l bg-[var(--card)]",
                slideIn ? "border-[var(--border)]" : "border-transparent",
              )}
              style={{ width: slideIn ? "var(--detail-w)" : 0 }}
            >
              <div
                className={cn(
                  "detail-slide h-full overflow-auto p-4",
                  slideIn ? "translate-x-0 opacity-100" : "translate-x-full opacity-0",
                )}
                style={{ width: "var(--detail-w)" }}
              >
                {pane === "grid" && selected ? (
                  <Detail
                    tool={selected}
                    onBack={() => setSelected(null)}
                    onLaunch={() => tryLaunch(selected)}
                    onInstall={async () => {
                      const need = (selected.host_needs || []).find((n) => !n.found);
                      const cmd = runtimeInstallCommand(need?.name || selected.runtime || "");
                      if (!cmd) {
                        showError("No install command for this runtime on this OS");
                        return;
                      }
                      try {
                        await navigator.clipboard.writeText(cmd);
                      } catch {
                        /* ignore */
                      }
                      toast(cmd);
                    }}
                    onPin={async () => {
                      try {
                        const p = await ipc.pinTool(selected.id);
                        toast(`Pinned ${p}`);
                      } catch (e) {
                        showError((e as Error).message);
                      }
                    }}
                    onFav={async () => {
                      await ipc.setFavorite(selected.id);
                      await loadTools();
                    }}
                    onTrust={async () => {
                      await ipc.setTrusted(selected.id, !selected.trusted);
                      await loadTools();
                    }}
                    onForget={async () => {
                      await ipc.forgetTool(selected.id);
                      setSelected(null);
                      await loadTools();
                    }}
                    onFolder={() => ipc.openFolder(selected.id)}
                    onReadme={() => ipc.openReadme(selected.id)}
                    onGithub={() => ipc.openGithub(selected.id)}
                    onFork={async () => {
                      if (selected.github_owner && selected.github_repo) {
                        await ipc.openGithubPage(selected.github_owner, selected.github_repo, "fork");
                      }
                    }}
                    onEditor={() => ipc.openEditor(selected.id)}
                  />
                ) : null}
                {pane === "discover" && selectedDiscover ? (
                  <DiscoverDetail
                    repo={selectedDiscover}
                    local={allTools.find((t) => t.github_owner === selectedDiscover.owner && t.github_repo === selectedDiscover.repo)}
                    progress={dl}
                    onBack={() => setSelectedDiscover(null)}
                    onStart={() => {
                      const t = allTools.find((x) => x.github_owner === selectedDiscover.owner && x.github_repo === selectedDiscover.repo);
                      if (t) tryLaunch(t);
                      else toast("Install first");
                    }}
                    onView={() => ipc.openGithubPage(selectedDiscover.owner, selectedDiscover.repo, "view")}
                    onFork={() => ipc.openGithubPage(selectedDiscover.owner, selectedDiscover.repo, "fork")}
                    onReadme={() => ipc.openGithubPage(selectedDiscover.owner, selectedDiscover.repo, "readme")}
                    onInstall={() => installRepo(selectedDiscover)}
                  />
                ) : null}
              </div>
            </aside>
          </div>
        </div>
      </section>

      {menu ? (
        <div
          className="pop-in fixed z-20 min-w-[220px] rounded-gd border border-[var(--border)] bg-[var(--card)] p-1.5 shadow-lg"
          style={{ left: menu.x, top: menu.y }}
          onMouseLeave={() => setMenu(null)}
        >
          {[
            ["Start", () => tryLaunch(menu.tool)],
            ["Open folder", () => ipc.openFolder(menu.tool.id)],
            ["Favorite", () => ipc.setFavorite(menu.tool.id).then(loadTools)],
            ["Forget", () => ipc.forgetTool(menu.tool.id).then(() => { setSelected(null); loadTools(); })],
          ].map(([label, fn]) => (
            <button key={String(label)} type="button" className="block w-full rounded-lg px-3 py-2 text-left text-sm hover:bg-[var(--hover)]" onClick={() => { (fn as () => void)(); setMenu(null); }}>
              {label as string}
            </button>
          ))}
        </div>
      ) : null}

      {palette ? (
        <div className="overlay-in fixed inset-0 z-40 grid justify-items-center bg-[var(--overlay)] pt-[12vh]" onClick={() => setPalette(false)}>
          <div className="pop-in w-[min(560px,calc(100%-32px))] overflow-hidden rounded-[14px] border border-[var(--border)] bg-[var(--card)]" onClick={(e) => e.stopPropagation()}>
            <Input className="h-12 rounded-none border-0 border-b border-[var(--border)]" placeholder="Launch a tool…" value={paletteQ} onChange={(e) => setPaletteQ(e.target.value)} autoFocus />
            <div className="max-h-[360px] overflow-auto p-1.5">
              {allTools.filter((t) => t.name.toLowerCase().includes(paletteQ.toLowerCase())).slice(0, 20).map((t) => (
                <button key={t.id} type="button" className="flex w-full items-center gap-2 rounded-lg px-3 py-2 text-left hover:bg-[var(--hover)]" onClick={() => { setPalette(false); tryLaunch(t); }}>
                  <ToolIcon tool={t} size="28px" />
                  {t.name}
                </button>
              ))}
            </div>
          </div>
        </div>
      ) : null}

      <div className="fixed bottom-4 right-4 z-30 flex flex-col gap-2">
        {toasts.map((t) => (
          <div key={t.id} className={cn("rounded-gd border border-[var(--border)] bg-[var(--card)] px-3 py-2 text-sm shadow", t.out ? "toast-out" : "toast-in")}>{t.text}</div>
        ))}
      </div>

      <Dialog open={!!pending} onOpenChange={(o) => { if (!o) setPending(null); }}>
        <DialogContent>
          <DialogTitle>Launch untrusted tool?</DialogTitle>
          <DialogDescription>This item is marked untrusted. Confirm the exact command before the first run.</DialogDescription>
          <pre className="mt-3 overflow-auto rounded-gd bg-[var(--sidebar)] p-2.5 text-xs">{pending?.launch_command || "(none)"}</pre>
          <div className="mt-4 flex justify-end gap-2">
            <Button variant="ghost" onClick={() => setPending(null)}>Cancel</Button>
            <Button onClick={confirmLaunch}>Launch</Button>
          </div>
        </DialogContent>
      </Dialog>
    </div>
  );
}

function RuntimePill({ tool }: { tool: Tool }) {
  const st = planStatus(tool);
  const color = st === "ready" ? "bg-[var(--ok)]" : st === "missing-runtime" ? "bg-[var(--accent)]" : "bg-[var(--muted)]";
  return (
    <span className="inline-flex items-center gap-1.5 rounded-full border border-[var(--border)] px-2 py-0.5 text-[11px] text-[var(--muted)]">
      <span className={cn("h-2 w-2 rounded-full", color)} title={statusLabel(st)} />
      {runtimeLabel(tool)}
    </span>
  );
}

function Empty({ status, scanning, githubOnly, onSettings, onRescan }: { status: ScanStatus; scanning: boolean; githubOnly: boolean; onSettings: () => void; onRescan: () => void }) {
  const where = status.current_root ? ` under ${status.current_root}` : "";
  const scanningCopy = `GitDock is discovering GitHub tools${where}. Nothing is executed during a scan.`;
  return (
    <div className="mx-auto max-w-lg py-16 text-center">
      <h2 className="text-xl font-semibold">{scanning ? "Scanning…" : "No tools yet"}</h2>
      <p className="mt-2 text-sm text-[var(--muted)]">
        {scanning
          ? scanningCopy
          : githubOnly
            ? "GitDock lists GitHub clones (folders with a .git remote on github.com), linked releases, and Discover downloads."
            : "GitDock looks through these folders for GitHub clones, AppImages, scripts, and desktop entries."}
      </p>
      {status.roots?.length ? (
        <ul className="mt-4 text-left text-sm">
          {status.roots.map((r) => (
            <li key={r} className="flex justify-between border-b border-[var(--border)] py-1">
              <span>{r}</span>
              <span className="text-[var(--muted)]">{scanning ? "Scanning…" : "Ready"}</span>
            </li>
          ))}
        </ul>
      ) : null}
      <div className="mt-4 flex justify-center gap-2">
        <Button variant="ghost" onClick={onSettings}>Open Settings</Button>
        <Button onClick={onRescan}>Rescan</Button>
      </div>
    </div>
  );
}

function Detail({
  tool, onBack, onLaunch, onInstall, onPin, onFav, onTrust, onForget, onFolder, onReadme, onGithub, onFork, onEditor,
}: {
  tool: Tool;
  onBack: () => void;
  onLaunch: () => void;
  onInstall: () => void;
  onPin: () => void;
  onFav: () => void;
  onTrust: () => void;
  onForget: () => void;
  onFolder: () => void;
  onReadme: () => void;
  onGithub: () => void;
  onFork: () => void;
  onEditor: () => void;
}) {
  const blurb = cleanDesc(tool.description, 360) || actionPreview(tool);
  const docs = (tool.tags || []).includes("docs-only") || tool.intent === "docs-only";
  const st = planStatus(tool);
  const stack = [runtimeLabel(tool), tool.framework, tool.role].filter(Boolean).join(" · ");
  const missing = (tool.host_needs || []).some((n) => !n.found);
  const gh = !!(tool.github_owner && tool.github_repo);
  return (
    <div>
      <div className="mb-4 flex flex-wrap gap-2">
        <Button variant="ghost" onClick={onBack}>Return</Button>
        <Button onClick={onLaunch}><Play className="h-4 w-4" />Start</Button>
        {gh ? <Button variant="ghost" onClick={onFork}><GitFork className="h-4 w-4" />Fork</Button> : null}
        {gh ? <Button variant="ghost" onClick={onGithub}><Github className="h-4 w-4" />View</Button> : null}
        <Button variant="ghost" onClick={onReadme}><FileText className="h-4 w-4" />README</Button>
        {missing ? <Button onClick={onInstall}>Install</Button> : null}
      </div>
      <ToolIcon tool={tool} size="64px" />
      <h2 className="mt-3 text-xl font-semibold">{tool.name}</h2>
      <div className="break-all text-xs text-[var(--muted)]">{tool.path}</div>
      <div className="mt-2 flex flex-wrap items-center gap-2">
        <RuntimePill tool={tool} />
        <Badge>{statusLabel(st)}</Badge>
        {docs ? <Badge>docs-only</Badge> : null}
        {!tool.trusted ? <Badge className="border-[var(--danger)] text-[var(--danger)]">untrusted</Badge> : null}
        {tool.missing_on_disk ? <Badge>missing on disk</Badge> : null}
        {(tool.tags || []).includes("remote-mismatch") ? <Badge>remote changed</Badge> : null}
      </div>
      <p className="mt-3 text-sm leading-relaxed">{blurb}</p>
      {stack ? <p className="mt-2 text-xs text-[var(--muted)]">Stack · {stack}</p> : null}
      {tool.entry_path ? <p className="mt-1 font-mono text-xs text-[var(--muted)]">Entry · {tool.entry_path}</p> : null}
      {tool.launch_command ? <p className="mt-1 font-mono text-xs text-[var(--muted)]">Run · {tool.launch_command}</p> : null}
      {tool.caveat ? <p className="mt-2 text-sm text-[var(--muted)]">{tool.caveat}</p> : null}
      {tool.host_needs?.length ? (
        <ul className="mt-3 text-xs text-[var(--muted)]">
          {tool.host_needs.map((n) => (
            <li key={n.name}>
              {n.found ? "●" : "○"} {n.name}
              {n.found ? "" : ` · ${runtimeInstallCommand(n.name) || "missing"}`}
            </li>
          ))}
        </ul>
      ) : null}
      {tool.citations?.length ? (
        <ul className="mt-3 list-disc pl-4 text-xs text-[var(--muted)]">
          {tool.citations.map((c, i) => (
            <li key={i}>{c.note}{c.path ? ` · ${c.path}` : ""}</li>
          ))}
        </ul>
      ) : null}
      <div className="mt-4 flex flex-col gap-2">
        <Button
          variant="ghost"
          onClick={async () => {
            const text = tool.launch_command || tool.path;
            try {
              await navigator.clipboard.writeText(text);
            } catch {
              /* ignore */
            }
          }}
        >
          <Copy className="h-4 w-4" /> Copy command
        </Button>
        <Button variant="ghost" onClick={onPin}>Pin to desktop</Button>
        <Button variant="ghost" onClick={onFav}><Star className="h-4 w-4" /> Favorite</Button>
        <Button variant="ghost" onClick={onFolder}><Folder className="h-4 w-4" /> Open folder</Button>
        <Button variant="ghost" onClick={onEditor}>Editor</Button>
        <Button variant="ghost" onClick={onTrust}><Shield className="h-4 w-4" /> {tool.trusted ? "Untrust" : "Trust"}</Button>
        <Button variant="ghost" onClick={onForget}>Forget</Button>
      </div>
    </div>
  );
}

function DownloadBar({ progress, onCancel }: { progress: DownloadProgress | null; onCancel: () => void }) {
  if (!progress || progress.status === "idle") return null;
  const pct = downloadPercent(progress.bytes || 0, progress.total || 0);
  const busy = !["done", "error", "cancelled"].includes(progress.status);
  return (
    <div className="mt-3 rounded-gd border border-[var(--border)] p-3 text-sm">
      <div className="font-medium">{progress.status === "downloading" ? "Downloading" : progress.status === "cloning" ? "Cloning" : progress.status}</div>
      <div className="mt-1 text-xs text-[var(--muted)]">
        {formatBytes(progress.bytes || 0)}
        {progress.total ? ` / ${formatBytes(progress.total)}` : ""}
        {pct != null ? ` · ${pct}%` : ""}
      </div>
      <div className="dl-bar mt-2">
        <span style={{ transform: `scaleX(${(pct ?? (busy ? 8 : 100)) / 100})` }} />
      </div>
      {progress.message ? <div className="mt-2 text-xs text-[var(--muted)]">{progress.message}</div> : null}
      {busy ? (
        <Button variant="ghost" size="sm" className="mt-2" onClick={onCancel}>Cancel</Button>
      ) : null}
    </div>
  );
}

function DiscoverDetail({
  repo, local, progress, onBack, onStart, onView, onFork, onReadme, onInstall,
}: {
  repo: DiscoverRepo;
  local?: Tool;
  progress: DownloadProgress | null;
  onBack: () => void;
  onStart: () => void;
  onView: () => void;
  onFork: () => void;
  onReadme: () => void;
  onInstall: () => void;
}) {
  const blurb = cleanDesc(repo.description, 360);
  return (
    <div>
      <div className="mb-4 flex flex-wrap gap-2">
        <Button variant="ghost" onClick={onBack}>Return</Button>
        <Button onClick={onStart} disabled={!local || !String(local.launch_command || "").trim()}><Play className="h-4 w-4" />Start</Button>
        <Button variant="ghost" onClick={onFork}><GitFork className="h-4 w-4" />Fork</Button>
        <Button variant="ghost" onClick={onView}><Github className="h-4 w-4" />View</Button>
        <Button variant="ghost" onClick={onReadme}><FileText className="h-4 w-4" />README</Button>
        <Button onClick={onInstall}>Install</Button>
      </div>
      <ToolIcon
        tool={local ? { id: local.id, name: local.name, icon_path: local.icon_path, runtime: local.runtime } : { id: "", name: repo.repo, icon_path: null }}
        size="64px"
        kind={repo.language}
        avatarUrl={local?.icon_path ? null : repo.avatar_url}
        avatarOwner={repo.owner}
      />
      <h2 className="mt-3 text-xl font-semibold">{repo.repo}</h2>
      <div className="text-xs text-[var(--muted)]">{repo.owner}/{repo.repo}</div>
      {blurb ? <p className="mt-3 text-sm leading-relaxed">{blurb}</p> : null}
      <p className="mt-2 text-xs text-[var(--muted)]">
        ★ {compactNumber(repo.stars ?? 0)} · {compactNumber(repo.forks ?? 0)} forks
        {repo.language ? ` · ${repo.language}` : ""}
        {local ? " · installed locally" : ""}
      </p>
      <p className="mt-3 font-mono text-xs text-[var(--muted)]">
        Install runs git clone into your Downloads folder (or home). Nothing is executed until you press Start.
      </p>
      <DownloadBar progress={progress} onCancel={() => ipc.cancelDownload()} />
    </div>
  );
}

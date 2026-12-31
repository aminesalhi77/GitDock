/* GitDock UI — no framework. */
const BUILD = "0.1.5";
const ICONS = {
  grid: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/></svg>',
  list: '<svg viewBox="0 0 24 24"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1"/><circle cx="4" cy="12" r="1"/><circle cx="4" cy="18" r="1"/></svg>',
  star: '<svg viewBox="0 0 24 24"><polygon points="12 3 15 9 21 9.5 16.5 14 18 21 12 17.5 6 21 7.5 14 3 9.5 9 9"/></svg>',
  terminal: '<svg viewBox="0 0 24 24"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>',
  window: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="3" y1="8" x2="21" y2="8"/></svg>',
  box: '<svg viewBox="0 0 24 24"><path d="M21 16V8l-9-5-9 5v8l9 5 9-5z"/><path d="M3.5 8.5L12 13l8.5-4.5"/><line x1="12" y1="21" x2="12" y2="13"/></svg>',
  git: '<svg viewBox="0 0 24 24"><circle cx="6" cy="6" r="2"/><circle cx="6" cy="18" r="2"/><circle cx="18" cy="12" r="2"/><path d="M8 7v9"/><path d="M8 12h8"/></svg>',
  refresh: '<svg viewBox="0 0 24 24"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>',
  shield: '<svg viewBox="0 0 24 24"><path d="M12 3l8 3v6c0 5-3.5 8.5-8 9-4.5-.5-8-4-8-9V6l8-3z"/></svg>',
  search: '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><line x1="16.5" y1="16.5" x2="21" y2="21"/></svg>',
  sun: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><line x1="12" y1="2" x2="12" y2="5"/><line x1="12" y1="19" x2="12" y2="22"/><line x1="4.2" y1="4.2" x2="6.3" y2="6.3"/><line x1="17.7" y1="17.7" x2="19.8" y2="19.8"/><line x1="2" y1="12" x2="5" y2="12"/><line x1="19" y1="12" x2="22" y2="12"/><line x1="4.2" y1="19.8" x2="6.3" y2="17.7"/><line x1="17.7" y1="6.3" x2="19.8" y2="4.2"/></svg>',
  moon: '<svg viewBox="0 0 24 24"><path d="M21 14.5A8.5 8.5 0 1 1 9.5 3 7 7 0 0 0 21 14.5z"/></svg>',
  settings: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9c.3.6.9 1 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/></svg>',
  x: '<svg viewBox="0 0 24 24"><line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/></svg>',
  compass: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><polygon points="16 8 11 11 8 16 13 13 16 8"/></svg>',
  play: '<svg viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20 6 4"/></svg>',
  folder: '<svg viewBox="0 0 24 24"><path d="M3 7h6l2 2h10v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>',
  file: '<svg viewBox="0 0 24 24"><path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"/><polyline points="14 3 14 9 20 9"/></svg>',
};

const PALETTE = ["#c45c26", "#8c4a2f", "#b0892e", "#3f6f5a", "#3d5a73", "#6b4c7a", "#a34b1f", "#5c6b4a"];
const THEME_KEY = "gitdock.theme";
const ACCENT_KEY = "gitdock.accent";
const VIEW_KEY = "gitdock.view";
const ACCENTS = ["terracotta", "ocean", "forest", "amber", "violet", "slate", "system"];
const RUNTIME_LABEL = {
  rust: "Rust",
  python: "Python",
  node: "Node",
  go: "Go",
  godot: "Godot",
  shell: "Shell",
  appimage: "AppImage",
  "desktop-entry": "Desktop",
  binary: "CLI",
};

const state = {
  tools: [],
  allTools: [],
  filter: "all",
  query: "",
  selected: null,
  pendingLaunch: null,
  lastStatus: null,
  view: "grid",
  paletteIndex: 0,
  paletteHits: [],
  config: { include_unknown_executables: false, github_metadata: false, github_only: true, include_other_git: false, include_local_apps: false, theme: "system", accent: "terracotta", scan_roots: [], download_dir: null, github_token: "" },
  pane: "grid",
  discoverOpen: false,
  discoverChip: "all",
  discoverHits: [],
  discoverMode: "trending",
  discoverSeq: 0,
  discoverPick: null,
  lastDownload: null,
  dlTimer: null,
  lastScanError: "",
};

function el(id) {
  return document.getElementById(id);
}

function onClick(id, fn) {
  const n = el(id);
  if (n) n.addEventListener("click", fn);
}

function mountIcons(root = document) {
  root.querySelectorAll(".ico[data-icon]").forEach((el) => {
    const name = el.getAttribute("data-icon");
    el.innerHTML = ICONS[name] || "";
  });
}

function readStoredTheme() {
  try {
    const t = localStorage.getItem(THEME_KEY);
    if (t === "light" || t === "dark" || t === "system") return t;
  } catch (err) { /* private mode */ }
  return null;
}

function writeStoredTheme(theme) {
  try { localStorage.setItem(THEME_KEY, theme); } catch (err) { /* private mode */ }
}

function readStoredAccent() {
  try {
    const a = localStorage.getItem(ACCENT_KEY);
    if (ACCENTS.indexOf(a) !== -1) return a;
  } catch (err) { /* private mode */ }
  return null;
}

function writeStoredAccent(accent) {
  try { localStorage.setItem(ACCENT_KEY, accent); } catch (err) { /* private mode */ }
}

function applyAccent(accent) {
  const name = ACCENTS.indexOf(accent) !== -1 ? accent : "terracotta";
  document.documentElement.setAttribute("data-accent", name);
  document.querySelectorAll(".swatch").forEach((el) => {
    el.classList.toggle("active", el.getAttribute("data-accent") === name);
  });
}

function persistAccent(accent) {
  const name = ACCENTS.indexOf(accent) !== -1 ? accent : "terracotta";
  state.config.accent = name;
  writeStoredAccent(name);
  applyAccent(name);
  invokeCmd("save_config", { config: state.config }).catch((e) => {
    showError(`Could not save accent: ${e.message || e}`);
  });
}

function readView() {
  try {
    const v = localStorage.getItem(VIEW_KEY);
    if (v === "list" || v === "grid") return v;
  } catch (err) { /* private mode */ }
  return "grid";
}

function writeView(view) {
  try { localStorage.setItem(VIEW_KEY, view); } catch (err) { /* private mode */ }
}

function resolvedDark(theme) {
  const mode = theme || "system";
  return mode === "dark" || (mode === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
}

function applyTheme(theme) {
  const dark = resolvedDark(theme);
  document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
  const ico = document.querySelector("#themeBtn .ico");
  if (ico) {
    ico.setAttribute("data-icon", dark ? "sun" : "moon");
    ico.innerHTML = ICONS[dark ? "sun" : "moon"];
  }
  const btn = document.getElementById("themeBtn");
  if (btn) btn.title = dark ? "Switch to light theme" : "Switch to dark theme";
}

function persistTheme(theme) {
  state.config.theme = theme;
  writeStoredTheme(theme);
  invokeCmd("save_config", { config: state.config }).catch((e) => {
    showError(`Could not save theme: ${e.message || e}`);
  });
}

function applyView(view) {
  state.view = view === "list" ? "list" : "grid";
  writeView(state.view);
  const g = el("viewGrid");
  const l = el("viewList");
  if (g) g.classList.toggle("active", state.view === "grid");
  if (l) l.classList.toggle("active", state.view === "list");
  renderGrid();
}

function tauriInvokeFn() {
  const g = window.__TAURI__ || {};
  const internals = window.__TAURI_INTERNALS__ || {};
  return (g.core && g.core.invoke)
    || g.invoke
    || (g.tauri && g.tauri.invoke)
    || internals.invoke
    || null;
}

function isTauri() {
  return typeof tauriInvokeFn() === "function";
}

async function invokeCmd(cmd, args = {}) {
  const invoke = tauriInvokeFn();
  if (typeof invoke === "function") {
    try {
      return await invoke(cmd, args);
    } catch (e) {
      const msg = typeof e === "string" ? e : (e && e.message) || String(e);
      const err = new Error(msg);
      if (msg.indexOf("untrusted:") === 0 || msg.indexOf("confirmation") !== -1) err.status = 403;
      if (msg === "unknown tool") err.status = 404;
      if (msg.toLowerCase().indexOf("rate limit") !== -1) err.status = 429;
      throw err;
    }
  }
  return httpInvoke(cmd, args);
}

async function httpInvoke(cmd, args) {
  const json = (path, opts) => apiFetch(path, opts);
  switch (cmd) {
    case "list_tools":
      return json(`/api/tools?q=${encodeURIComponent(args.q || "")}&filter=${encodeURIComponent(args.filter || "all")}`);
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
      const r = await json("/api/pin", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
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
    case "open_github_page":
      return json("/api/open-github-page", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ owner: args.owner, repo: args.repo, page: args.page || "view" }) });
    case "open_github":
      return json("/api/open-github", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_editor":
      return json("/api/open-editor", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "check_updates": {
      const r = await json("/api/check-updates", { method: "POST" });
      return typeof r === "number" ? r : (r && ((r.marked != null ? r.marked : r)));
    }
    case "set_launch_opts":
      return json("/api/launch-opts", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id, working_dir: args.working_dir, env_vars: args.env_vars }) });
    case "tool_icon":
      return `/api/icon?id=${encodeURIComponent(args.id)}`;
    case "discover_icon":
      return `/api/discover/icon?owner=${encodeURIComponent(args.owner || "")}&url=${encodeURIComponent(args.url || "")}`;
    case "discover_search":
      return json(`/api/discover?q=${encodeURIComponent(args.q || "")}&category=${encodeURIComponent(args.category || "all")}`);
    case "discover_trending":
      return json(`/api/discover/trending?category=${encodeURIComponent(args.category || "all")}`);
    case "discover_watchers":
      return json(`/api/discover/watchers?repos=${encodeURIComponent((args.repos || []).join(","))}`);
    case "discover_assets":
      return json(`/api/discover/assets?owner=${encodeURIComponent(args.owner || "")}&repo=${encodeURIComponent(args.repo || "")}`);
    case "start_download":
      return json("/api/discover/download", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ url: args.url, filename: args.filename, owner: args.owner, repo: args.repo, description: args.description || null, extract: !!args.extract }) });
    case "download_progress":
      return json("/api/discover/progress");
    case "cancel_download":
      return json("/api/discover/cancel", { method: "POST" });
    default:
      throw new Error(`unknown command ${cmd}`);
  }
}

async function apiFetch(path, opts) {
  const res = await fetch(path, opts);
  const text = await res.text();
  let data = null;
  try { data = text ? JSON.parse(text) : null; } catch (err) { data = { error: text }; }
  if (!res.ok) {
    const err = new Error((data && data.error) || res.statusText);
    err.status = res.status;
    err.data = data;
    throw err;
  }
  return data;
}

function showError(msg) {
  const text = String(msg || "").trim();
  if (!text) return;
  const banner = document.getElementById("errorBanner");
  const el = document.getElementById("errorText");
  if (!banner || !el) return;
  el.textContent = text;
  banner.classList.remove("hidden");
}

function clearError() {
  const banner = document.getElementById("errorBanner");
  if (banner) banner.classList.add("hidden");
}

function toast(msg) {
  const host = document.getElementById("toasts");
  if (!host) return;
  const el = document.createElement("div");
  el.className = "toast";
  el.textContent = msg;
  host.appendChild(el);
  setTimeout(() => {
    el.classList.add("out");
    setTimeout(() => el.remove(), 180);
  }, 2800);
}

function hue(id) {
  let h = 0;
  for (let i = 0; i < id.length; i += 1) h = (h * 31 + id.charCodeAt(i)) >>> 0;
  return PALETTE[h % PALETTE.length];
}

function initials(name) {
  const parts = String(name || "?").trim().split(/[\s._-]+/).filter(Boolean);
  const a = (parts[0] || "?").slice(0, 1);
  const b = (parts[1] || parts[0] || "").slice(1, 2) || (parts[0] || "").slice(1, 2);
  return (a + b).toUpperCase();
}

function cleanDesc(s, max) {
  let x = String(s || "");
  x = x.replace(/<<<<<<<[^\n]*\n?/g, "").replace(/^=======\s*$/gm, "").replace(/>>>>>>>[^\n]*\n?/g, "");
  x = x.replace(/<[^>]+>/g, " ");
  x = x.replace(/!\[[^\]]*\]\([^)]*\)/g, "");
  x = x.replace(/\[([^\]]+)\]\([^)]*\)/g, "$1");
  x = x.replace(/\[![^\]]*/g, "");
  x = x.replace(/https?:\/\/\S+/g, "");
  x = x.replace(/[#*_>`]+/g, " ");
  x = x.replace(/\s+/g, " ").trim();
  const cap = max || 180;
  if (x.length > cap) {
    const slice = x.slice(0, cap - 1);
    const sp = slice.lastIndexOf(" ");
    x = `${(sp > cap / 3 ? slice.slice(0, sp) : slice).trim()}…`;
  }
  return x;
}

function runtimeLabel(tool) {
  const key = (tool.runtime || "").toString().toLowerCase();
  return RUNTIME_LABEL[key] || (tool.launch_mode === "terminal" ? "CLI" : tool.kind);
}

function scanRoots() {
  if (state.lastStatus && state.lastStatus.roots && state.lastStatus.roots.length) return state.lastStatus.roots;
  if (state.config.scan_roots && state.config.scan_roots.length) return state.config.scan_roots;
  return [];
}

function updateCounts(all) {
  const list = Array.isArray(all) ? all : [];
  const n = {
    all: list.length,
    favorites: list.filter((t) => t.favorite).length,
    cli: list.filter((t) => t.launch_mode === "terminal").length,
    gui: list.filter((t) => t.launch_mode === "gui").length,
    appimages: list.filter((t) => t.kind === "appimage").length,
    repos: list.filter((t) => t.kind === "repo").length,
    "needs-update": list.filter((t) => (t.tags || []).includes("needs-update")).length,
    untrusted: list.filter((t) => !t.trusted).length,
  };
  document.querySelectorAll(".nav-count").forEach((el) => {
    const key = el.getAttribute("data-count");
    el.textContent = n[key] || 0;
  });
}

function matchFilter(tool, filter) {
  switch (filter) {
    case "favorites": return !!tool.favorite;
    case "cli": return tool.launch_mode === "terminal";
    case "gui": return tool.launch_mode === "gui";
    case "appimages": return tool.kind === "appimage";
    case "repos": return tool.kind === "repo";
    case "needs-update": return (tool.tags || []).includes("needs-update");
    case "untrusted": return !tool.trusted;
    default: return true;
  }
}

function filterToolList(all, filter, q) {
  const list = Array.isArray(all) ? all : [];
  const ql = String(q || "").toLowerCase();
  return list.filter((t) => {
    if (!matchFilter(t, filter || "all")) return false;
    if (!ql) return true;
    const gh = `${t.github_owner || ""}/${t.github_repo || ""}`;
    return fuzzy(t.name, ql)
      || fuzzy(t.path, ql)
      || fuzzy(t.runtime, ql)
      || fuzzy(gh, ql)
      || (t.tags || []).some((tag) => fuzzy(tag, ql));
  });
}

function applyNavFilter(filter) {
  state.filter = filter || "all";
  state.tools = filterToolList(state.allTools, state.filter, state.query);
  updateCounts(state.allTools);
  setPane("grid");
  renderDetail();
  loadTools();
}

function renderEmpty() {
  const empty = el("empty");
  const rootsEl = el("emptyRoots");
  const label = el("emptyRootsLabel");
  const configure = el("emptyConfigure");
  if (!empty) return;
  empty.classList.remove("hidden");
  const titles = {
    favorites: ["No favorites", "Star a tool from the detail panel or the context menu."],
    untrusted: ["Nothing untrusted", "Low-confidence binaries appear here when unknown executables are enabled."],
    "needs-update": ["No updates", "Use Check updates to compare git remotes. Scanning itself stays offline."],
    cli: ["No CLI tools", "Terminal launchers show up here after a scan finds scripts or binaries."],
    gui: ["No GUI tools", "Desktop apps and window launchers appear here."],
    appimages: ["No AppImages", "Drop an AppImage into Downloads or another scan root, then Rescan."],
    repos: ["No repos", "GitHub clones under your scan roots appear here."],
  };
  const scanning = state.lastStatus && state.lastStatus.status === "scanning";
  empty.classList.toggle("scanning", !!scanning);
  const title = el("emptyTitle");
  const body = el("emptyBody");
  if (titles[state.filter]) {
    if (title) title.textContent = titles[state.filter][0];
    if (body) body.textContent = titles[state.filter][1];
    if (rootsEl) rootsEl.classList.add("hidden");
    if (label) label.classList.add("hidden");
    if (configure) configure.classList.add("hidden");
    return;
  }
  const githubOnly = state.config.github_only !== false;
  if (title) {
    title.textContent = scanning
      ? "Scanning…"
      : (githubOnly ? "No GitHub tools yet" : "No tools yet");
  }
  if (body) {
    body.textContent = scanning
      ? "GitDock is reading metadata under these folders. Nothing is executed during a scan."
      : (githubOnly
        ? "GitDock lists GitHub clones (folders with a .git remote on github.com), linked releases, and Discover downloads. Turn on Local in the top bar or disable GitHub repos only in Settings to include other apps."
        : "GitDock looks through these folders for GitHub clones, AppImages, scripts, and desktop entries.");
  }
  const roots = scanRoots();
  if (rootsEl) rootsEl.innerHTML = "";
  if (rootsEl && roots.length) {
    roots.forEach((r) => {
      const li = document.createElement("li");
      const path = document.createElement("span");
      path.textContent = r;
      const chip = document.createElement("span");
      chip.className = "chip";
      chip.textContent = scanning ? "Scanning…" : "Ready";
      li.append(path, chip);
      rootsEl.appendChild(li);
    });
    rootsEl.classList.remove("hidden");
    if (label) label.classList.remove("hidden");
  } else {
    if (rootsEl) rootsEl.classList.add("hidden");
    if (label) label.classList.add("hidden");
  }
  if (configure) configure.classList.remove("hidden");
}

function bindCard(el, tool) {
  el.addEventListener("click", () => select(tool));
  el.addEventListener("dblclick", () => tryLaunch(tool));
  el.addEventListener("contextmenu", (ev) => { ev.preventDefault(); select(tool); showMenu(ev.clientX, ev.clientY, tool); });
  el.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") tryLaunch(tool);
  });
}

const FALLBACK_MARK = '<svg class="fallback-mark" viewBox="0 0 32 32" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="2.2" d="M8 20h16M10 20V12a6 6 0 0 1 12 0v8"/><circle cx="16" cy="11" r="2" fill="currentColor"/></svg>';

function applyFallbackIcon(icon, tool) {
  if (icon.classList.contains("fallback")) return;
  icon.classList.add("fallback");
  icon.style.background = "";
  const mark = document.createElement("div");
  mark.innerHTML = FALLBACK_MARK;
  const mono = document.createElement("span");
  mono.className = "mono";
  mono.textContent = initials(tool.name);
  icon.innerHTML = "";
  icon.append(mark.firstChild, mono);
}

function makeIcon(tool, size) {
  const icon = document.createElement("div");
  icon.className = "card-icon";
  if (size) {
    icon.style.width = size;
    icon.style.height = size;
  }
  applyFallbackIcon(icon, tool);
  if (!(tool.icon_path && tool.id)) return icon;
  icon.classList.add("is-icon-loading");
  const img = new Image();
  img.alt = "";
  let done = false;
  const finish = (ok) => {
    if (done) return;
    done = true;
    icon.classList.remove("is-icon-loading");
    if (!ok) return;
    icon.classList.remove("fallback");
    icon.innerHTML = "";
    img.style.opacity = "0";
    icon.appendChild(img);
    requestAnimationFrame(() => { img.style.opacity = "1"; });
  };
  const timer = setTimeout(() => finish(false), 4000);
  img.addEventListener("load", () => { clearTimeout(timer); finish(true); });
  img.addEventListener("error", () => { clearTimeout(timer); finish(false); });
  invokeCmd("tool_icon", { id: tool.id }).then((u) => {
    if (!u) {
      clearTimeout(timer);
      finish(false);
      return;
    }
    img.src = u;
  }).catch(() => {
    clearTimeout(timer);
    finish(false);
  });
  return icon;
}

function metaBits(tool) {
  const meta = document.createElement("div");
  meta.className = "card-meta";
  const kind = document.createElement("span");
  kind.className = "badge";
  kind.textContent = tool.kind;
  meta.appendChild(kind);
  const rt = document.createElement("span");
  rt.className = "badge runtime";
  rt.textContent = runtimeLabel(tool);
  meta.appendChild(rt);
  if (tool.clone_count && tool.clone_count > 1) {
    const c = document.createElement("span");
    c.className = "badge clone";
    c.textContent = `${tool.clone_count} clones`;
    meta.appendChild(c);
  }
  if ((tool.tags || []).includes("docs-only") || tool.intent === "docs-only") {
    const d = document.createElement("span");
    d.className = "badge";
    d.textContent = "docs-only";
    meta.appendChild(d);
  }
  if (!tool.trusted) {
    const u = document.createElement("span");
    u.className = "badge warn";
    u.textContent = "untrusted";
    meta.appendChild(u);
  }
  if (tool.favorite) {
    const s = document.createElement("span");
    s.className = "star";
    s.textContent = "★";
    meta.appendChild(s);
  }
  return meta;
}

function renderGrid() {
  const grid = el("grid");
  const empty = el("empty");
  if (!grid || !empty) return;
  if (!Array.isArray(state.tools)) state.tools = [];
  grid.innerHTML = "";
  grid.className = state.view === "list" ? "list" : "grid";
  if (state.pane === "discover" || state.pane === "settings") {
    grid.classList.add("hidden");
    empty.classList.add("hidden");
    return;
  }
  if (!state.tools.length) {
    grid.classList.add("hidden");
    renderEmpty();
    return;
  }
  grid.classList.remove("hidden");
  empty.classList.add("hidden");
  state.tools.forEach((tool, i) => {
    const canRun = !!(tool.launch_command && String(tool.launch_command).trim());
    if (state.view === "list") {
      const el = document.createElement("article");
      el.className = "row" + (state.selected && state.selected.id === tool.id ? " selected" : "");
      el.tabIndex = 0;
      el.style.setProperty("--stagger", String(i));
      const body = document.createElement("div");
      body.className = "row-body";
      const name = document.createElement("div");
      name.className = "card-name";
      name.textContent = tool.name;
      const path = document.createElement("div");
      path.className = "row-path";
      path.textContent = tool.path;
      body.append(name, path);
      const go = document.createElement("button");
      go.type = "button";
      go.className = "primary row-launch";
      go.textContent = canRun ? "Launch" : "Inspect";
      go.addEventListener("click", (ev) => { ev.stopPropagation(); tryLaunch(tool); });
      el.append(makeIcon(tool, "36px"), body, go);
      bindCard(el, tool);
      grid.appendChild(el);
      return;
    }
    const el = document.createElement("article");
    el.className = "card" + (state.selected && state.selected.id === tool.id ? " selected" : "");
    el.tabIndex = 0;
    el.style.setProperty("--stagger", String(i));
    const name = document.createElement("div");
    name.className = "card-name";
    name.textContent = tool.name;
    const sub = document.createElement("div");
    sub.className = "card-sub";
    sub.textContent = tool.github_owner && tool.github_repo
      ? `${tool.github_owner}/${tool.github_repo}`
      : (tool.path || "");
    const bits = [makeIcon(tool), name, sub];
    const blurb = cleanDesc(tool.description);
    if (blurb) {
      const desc = document.createElement("div");
      desc.className = "card-desc";
      desc.textContent = blurb;
      bits.push(desc);
    }
    bits.push(metaBits(tool));
    el.append(...bits);
    bindCard(el, tool);
    grid.appendChild(el);
  });
}

function select(tool) {
  state.discoverPick = null;
  state.selected = tool;
  renderGrid();
  renderDetail();
}

function closeDetail() {
  state.selected = null;
  state.discoverPick = null;
  renderDetail();
  if (state.pane === "discover") renderDiscoverResults(state.discoverHits);
  else renderGrid();
}

function selectDiscover(repo) {
  state.selected = null;
  state.discoverPick = repo;
  renderDiscoverResults(state.discoverHits);
  renderDetail();
}

function renderDetail() {
  const pane = document.getElementById("detail");
  const body = document.getElementById("detailBody");
  if (!pane || !body) return;
  pane.classList.remove("hidden");
  if (state.discoverPick) {
    const repo = state.discoverPick;
    pane.classList.add("open");
    const stars = Number(repo.stars || 0).toLocaleString();
    const desc = cleanDesc(repo.description, 420) || "No description on GitHub yet.";
    body.innerHTML = `
      <div class="detail-bar">
        <button type="button" class="ghost" id="dBack">Return</button>
        <button type="button" class="primary" id="dInstall">Install</button>
      </div>
      <div id="dIcon"></div>
      <h2>${escapeHtml(repo.repo)}</h2>
      <div class="path">${escapeHtml(repo.owner)}/${escapeHtml(repo.repo)}</div>
      <div class="detail-stats">
        <span class="badge">★ ${escapeHtml(stars)}</span>
        ${repo.license ? `<span class="badge">${escapeHtml(repo.license)}</span>` : ""}
        ${repo.latest_tag ? `<span class="badge">${escapeHtml(repo.latest_tag)}</span>` : `<span class="badge">GitHub</span>`}
      </div>
      <p class="detail-lead">${escapeHtml(desc)}</p>
    `;
    const dIcon = document.getElementById("dIcon");
    if (dIcon) {
      dIcon.replaceWith(makeIcon({
        name: repo.repo,
        github_owner: repo.owner,
        github_repo: repo.repo,
      }, "64px"));
    }
    const dBack = document.getElementById("dBack");
    if (dBack) dBack.onclick = () => closeDetail();
    const dInstall = document.getElementById("dInstall");
    if (dInstall) dInstall.onclick = () => installDiscover(repo);
    return;
  }
  const tool = state.selected;
  if (!tool) {
    pane.classList.remove("open");
    return;
  }
  pane.classList.add("open");
  const gh = tool.github_owner && tool.github_repo
    ? `${escapeHtml(tool.github_owner)}/${escapeHtml(tool.github_repo)}`
    : "—";
  const clones = tool.clone_count && tool.clone_count > 1 ? `${tool.clone_count} clones` : "unique";
  const canRun = !!(tool.launch_command && String(tool.launch_command).trim());
  const blurb = cleanDesc(tool.description, 360);
  const caveat = tool.caveat ? String(tool.caveat) : "";
  const docs = (tool.tags || []).includes("docs-only") || tool.intent === "docs-only";
  body.innerHTML = `
    <div class="detail-bar">
      <button type="button" class="ghost" id="dBack">Return</button>
      <button type="button" class="primary" id="dLaunch"><span class="ico" data-icon="play"></span>${canRun ? "Launch" : "Inspect"}</button>
    </div>
    <div id="dIcon"></div>
    <h2>${escapeHtml(tool.name)}</h2>
    <div class="path">${escapeHtml(tool.path)}</div>
    <div class="card-meta" style="margin-top:10px">
      <span class="badge">${escapeHtml(tool.kind)}</span>
      <span class="badge runtime">${escapeHtml(runtimeLabel(tool))}</span>
      <span class="badge">${escapeHtml(tool.launch_mode)}</span>
      ${docs ? `<span class="badge">docs-only</span>` : ""}
      ${tool.clone_count > 1 ? `<span class="badge clone">${escapeHtml(String(tool.clone_count))} clones</span>` : ""}
      ${tool.trusted ? "" : `<span class="badge warn">untrusted</span>`}
    </div>
    ${blurb ? `<p class="detail-lead">${escapeHtml(blurb)}</p>` : ""}
    ${caveat ? `<p class="hint detail-caveat">${escapeHtml(caveat)}</p>` : ""}
    <dl class="kv">
      <dt>GitHub</dt><dd>${gh}</dd>
      <dt>Clones</dt><dd>${escapeHtml(clones)}</dd>
      <dt>Command</dt><dd>${escapeHtml(tool.launch_command || "(none)")}</dd>
      <dt>Confidence</dt><dd>${Number(tool.confidence_score).toFixed(2)}</dd>
    </dl>
    <label class="field">Working directory
      <input id="dWorkdir" type="text" value="${escapeHtml(tool.working_dir || "")}" placeholder="optional" />
    </label>
    <div class="actions">
      <button type="button" class="ghost" id="dPin">Create desktop icon</button>
      <button type="button" class="ghost" id="dFav">${tool.favorite ? "Remove favorite" : "Add favorite"}</button>
      <button type="button" class="ghost" id="dEditor">Open in editor</button>
    </div>
  `;
  mountIcons(body);
  const dIcon = document.getElementById("dIcon");
  if (dIcon) dIcon.replaceWith(makeIcon(tool, "64px"));
  const dLaunch = document.getElementById("dLaunch");
  if (dLaunch) dLaunch.onclick = () => tryLaunch(tool);
  const dBack = document.getElementById("dBack");
  if (dBack) dBack.onclick = () => closeDetail();
  const dPin = document.getElementById("dPin");
  if (dPin) dPin.onclick = () => pin(tool);
  const dFav = document.getElementById("dFav");
  if (dFav) dFav.onclick = () => favorite(tool);
  const dEditor = document.getElementById("dEditor");
  if (dEditor) dEditor.onclick = () => editor(tool);
  const wd = document.getElementById("dWorkdir");
  wd.addEventListener("change", () => {
    invokeCmd("set_launch_opts", { id: tool.id, working_dir: wd.value.trim() || null, env_vars: tool.env_vars || {} })
      .then(() => toast("Working directory saved"))
      .catch((e) => showError(e.message));
  });
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

function showMenu(x, y, tool) {
  const menu = document.getElementById("menu");
  menu.classList.remove("hidden");
  menu.innerHTML = "";
  const items = [
    ["Launch", () => tryLaunch(tool)],
    ["Open folder", () => act("open_folder", tool, "Opened folder")],
    ["Open README", () => act("open_readme", tool, "Opened README")],
    ["Open GitHub", () => act("open_github", tool, "Opened GitHub")],
    ["Open in editor", () => editor(tool)],
    ["Create desktop icon", () => pin(tool)],
    [tool.favorite ? "Remove favorite" : "Toggle favorite", () => favorite(tool)],
    [tool.trusted ? "Mark untrusted" : "Toggle trust", () => trust(tool)],
    ["Forget", () => forget(tool)],
  ];
  items.forEach(([label, fn]) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = label;
    b.addEventListener("click", () => { hideMenu(); fn(); });
    menu.appendChild(b);
  });
  const w = menu.offsetWidth;
  const h = menu.offsetHeight;
  menu.style.left = `${Math.min(x, window.innerWidth - w - 8)}px`;
  menu.style.top = `${Math.min(y, window.innerHeight - h - 8)}px`;
}

function hideMenu() {
  const menu = document.getElementById("menu");
  if (menu) menu.classList.add("hidden");
}

async function act(cmd, tool, ok) {
  try {
    await invokeCmd(cmd, { id: tool.id });
    if (ok) toast(ok);
  } catch (err) {
    showError(err.message);
  }
}

async function tryLaunch(tool) {
  try {
    await invokeCmd("launch_tool", { id: tool.id, confirm: false });
    const canRun = !!(tool.launch_command && String(tool.launch_command).trim());
    if (canRun) toast(`Launched ${tool.name}`);
    else toast(tool.caveat || `Opened ${tool.name}`);
  } catch (err) {
    if (err.status === 403) {
      state.pendingLaunch = tool;
      document.getElementById("modalCmd").textContent = tool.launch_command || "(none)";
      document.getElementById("modal").classList.remove("hidden");
      return;
    }
    showError(err.message);
  }
}

async function confirmLaunch() {
  const tool = state.pendingLaunch;
  document.getElementById("modal").classList.add("hidden");
  if (!tool) return;
  try {
    await invokeCmd("launch_tool", { id: tool.id, confirm: true });
    toast(`Trusted and launched ${tool.name}`);
    await loadTools();
  } catch (err) {
    showError(err.message);
  }
}

async function pin(tool) {
  try {
    const r = await invokeCmd("pin_tool", { id: tool.id });
    const path = typeof r === "string" ? r : (r && r.path) || r;
    toast(`Desktop icon created`);
    if (path) toast(String(path));
  } catch (err) {
    showError(err.message);
  }
}

async function favorite(tool) {
  try {
    await invokeCmd("set_favorite", { id: tool.id });
    toast(tool.favorite ? "Removed from Favorites" : "Added to Favorites");
    await loadTools();
  } catch (err) {
    showError(err.message);
  }
}

async function trust(tool) {
  try {
    await invokeCmd("set_trusted", { id: tool.id, trusted: !tool.trusted });
    toast(tool.trusted ? "Marked untrusted" : "Marked trusted");
    await loadTools();
  } catch (err) {
    showError(err.message);
  }
}

async function editor(tool) {
  try {
    await invokeCmd("open_editor", { id: tool.id });
    toast("Opened in editor");
  } catch (err) {
    showError(err.message);
  }
}

async function forget(tool) {
  if (!confirm(`Forget ${tool.name}? It will be hidden from future scans.`)) return;
  try {
    await invokeCmd("forget_tool", { id: tool.id });
    state.selected = null;
    toast(`Forgot ${tool.name}`);
    await loadTools();
  } catch (err) {
    showError(err.message);
  }
}

async function loadTools() {
  try {
    const [tools, all] = await Promise.all([
      invokeCmd("list_tools", { q: state.query, filter: state.filter }),
      invokeCmd("list_tools", { q: "", filter: "all" }),
    ]);
    state.allTools = Array.isArray(all) ? all : (Array.isArray(tools) ? tools : []);
    state.tools = filterToolList(state.allTools, state.filter, state.query);
    updateCounts(state.allTools);
    if (state.selected) {
      state.selected = state.tools.find((t) => t.id === state.selected.id)
        || state.allTools.find((t) => t.id === state.selected.id)
        || null;
    }
    renderGrid();
    renderDetail();
  } catch (err) {
    showError(`Could not load tools: ${err.message || err}`);
    if (!state.allTools.length) {
      state.tools = [];
      renderGrid();
      renderDetail();
    }
  }
}

async function loadStatus() {
  try {
    const s = await invokeCmd("get_status");
    state.lastStatus = s;
    const dot = document.querySelector(".status .dot");
    const st = document.getElementById("statusText");
    if (st) st.textContent = s.message || s.status;
    if (dot) dot.className = "dot " + (s.status || "idle");
    if (s.status === "error" || s.error) {
      const msg = s.error || s.message || "Scan failed";
      if (state.lastScanError !== msg) {
        state.lastScanError = msg;
        showError(msg);
      }
    } else {
      state.lastScanError = "";
    }
    if (!state.tools.length && !state.discoverOpen) renderGrid();
    return s;
  } catch (err) {
    const dot = document.querySelector(".status .dot");
    const st = document.getElementById("statusText");
    if (st) st.textContent = "IPC error";
    if (dot) dot.className = "dot error";
    showError(`Could not reach GitDock: ${err.message || err}`);
    return null;
  }
}

async function rescan() {
  try {
    const st = el("statusText");
    if (st) st.textContent = "Scanning…";
    const dot = document.querySelector(".status .dot");
    if (dot) dot.className = "dot scanning";
    state.lastStatus = Object.assign({}, state.lastStatus || {}, { status: "scanning", message: "Scanning…" });
    if (state.pane === "grid") renderEmpty();
    await invokeCmd("scan_now");
    await pollUntilIdle();
  } catch (err) {
    showError(`Scan failed: ${err.message || err}`);
  }
}

async function pollUntilIdle() {
  for (let i = 0; i < 120; i += 1) {
    const s = await loadStatus();
    if (!s) {
      await new Promise((r) => setTimeout(r, 400));
      continue;
    }
    if (s.status !== "scanning") {
      if (s.status !== "error" && !s.error) clearError();
      await loadTools();
      const n = (state.allTools || state.tools || []).length;
      if (s.status === "done") toast(`Scan complete: ${s.found != null ? s.found : n} tools`);
      return;
    }
    await new Promise((r) => setTimeout(r, 400));
  }
  showError("Scan is taking longer than expected. Try Rescan.");
}

function formatBytes(n) {
  const v = Number(n) || 0;
  if (v < 1024) return `${v} B`;
  if (v < 1024 * 1024) return `${(v / 1024).toFixed(1)} KB`;
  return `${(v / (1024 * 1024)).toFixed(1)} MB`;
}

function showRate(msg) {
  const banner = document.getElementById("rateBanner");
  const el = document.getElementById("rateText");
  if (!banner || !el) return;
  el.textContent = msg;
  banner.classList.remove("hidden");
}

function hideRate() {
  const banner = document.getElementById("rateBanner");
  if (banner) banner.classList.add("hidden");
}

function syncSearchPlaceholder() {
  const search = el("search");
  if (!search) return;
  search.placeholder = state.pane === "discover" ? "Search GitHub repositories" : "Search tools";
}

function setPane(name) {
  const next = name || "grid";
  const enteringDiscover = next === "discover" && state.pane !== "discover";
  if (next !== "discover") state.discoverPick = null;
  if (next !== "grid") state.selected = null;
  state.pane = next;
  state.discoverOpen = state.pane === "discover";
  const show = (id, on) => {
    const n = el(id);
    if (n) n.classList.toggle("hidden", !on);
  };
  show("discover", state.pane === "discover");
  show("settingsView", state.pane === "settings");
  const grid = el("grid");
  const empty = el("empty");
  const detail = el("detail");
  if (detail) detail.classList.remove("hidden");
  if (state.pane === "settings") {
    try { fillSettings(); } catch (e) { showError(e.message || String(e)); }
    if (detail) detail.classList.remove("open");
  }
  if (state.pane === "grid") {
    renderGrid();
  } else {
    if (grid) grid.classList.add("hidden");
    if (empty) empty.classList.add("hidden");
    if (state.pane !== "discover" && detail) detail.classList.remove("open");
  }
  document.querySelectorAll("#nav button, #nav a").forEach((b) => {
    const nav = b.getAttribute("data-nav");
    const filter = b.getAttribute("data-filter");
    if (nav) b.classList.toggle("active", nav === state.pane);
    else b.classList.toggle("active", state.pane === "grid" && filter === state.filter);
  });
  const sb = el("settingsBtn");
  if (sb) sb.classList.toggle("active", state.pane === "settings");
  syncSearchPlaceholder();
  if (state.pane === "discover") {
    const search = el("search");
    const dq = el("discoverQ");
    if (search && dq && search.value && !dq.value) dq.value = search.value;
    renderDiscoverResults(state.discoverHits);
    if (enteringDiscover && (state.discoverMode !== "search" || !dq || !dq.value.trim())) loadTrending();
  }
  renderDetail();
  try {
    if (state.pane === "grid" && (location.hash === "#settingsView" || location.hash === "#discover")) {
      if (history.replaceState) {
        history.replaceState(null, "", location.pathname + location.search);
      } else {
        location.hash = "";
      }
    }
  } catch (e) { /* file:// */ }
}

function setDiscoverOpen(on) {
  setPane(on ? "discover" : "grid");
}

function renderAccentSwatches() {
  const host = document.getElementById("accentSwatches");
  if (!host || host.childElementCount) {
    applyAccent(state.config.accent || readStoredAccent() || "terracotta");
    return;
  }
  ACCENTS.forEach((name) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "swatch";
    b.setAttribute("data-accent", name);
    b.title = name;
    b.setAttribute("aria-label", name);
    b.addEventListener("click", () => persistAccent(name));
    host.appendChild(b);
  });
  applyAccent(state.config.accent || readStoredAccent() || "terracotta");
}

// Trending repos fill Discover before the first search, so the pane never opens empty.
async function loadTrending() {
  const seq = ++state.discoverSeq;
  state.discoverMode = "trending";
  state.discoverHits = [];
  state.discoverPick = null;
  const host = document.getElementById("discoverResults");
  if (host) host.innerHTML = "<p class=\"hint\">Loading trending repositories…</p>";
  try {
    const rows = await invokeCmd("discover_trending", { category: state.discoverChip });
    if (seq !== state.discoverSeq) return;
    state.discoverHits = Array.isArray(rows) ? rows : [];
    renderDiscoverResults(state.discoverHits);
    enrichWatchers(seq, state.discoverHits);
  } catch (err) {
    if (seq !== state.discoverSeq) return;
    state.discoverHits = [];
    if (host) host.innerHTML = "<p class=\"hint discover-empty\">Trending is unavailable right now. Search for a repository above, or try again in a moment.</p>";
    const msg = err.message || String(err);
    if (/rate limit/i.test(msg) || err.status === 429) showRate(msg);
  }
}

// Fills watcher counts on cards already on screen. Optional: failures leave the count blank.
async function enrichWatchers(seq, rows) {
  const names = rows.slice(0, 12).map((r) => `${r.owner}/${r.repo}`);
  if (!names.length) return;
  try {
    const found = await invokeCmd("discover_watchers", { repos: names });
    if (seq !== state.discoverSeq) return;
    const byName = new Map((Array.isArray(found) ? found : []).map((w) => [`${w.owner}/${w.repo}`.toLowerCase(), w.watchers]));
    rows.forEach((r) => {
      const w = byName.get(`${r.owner}/${r.repo}`.toLowerCase());
      if (w !== undefined) r.watchers = w;
    });
    renderDiscoverResults(state.discoverHits);
  } catch (e) {
    // Watcher counts are optional.
  }
}

function renderDiscoverResults(rows) {
  const host = document.getElementById("discoverResults");
  if (!host) return;
  host.innerHTML = "";
  if (!rows || !rows.length) {
    const p = document.createElement("p");
    p.className = "hint discover-empty";
    p.textContent = "Search GitHub for public repositories. Results show name and stars — not your local dock.";
    host.appendChild(p);
    return;
  }
  if (state.discoverMode === "trending") {
    const heading = document.createElement("p");
    heading.className = "hint";
    heading.textContent = "Trending: the most-starred repositories created in the last 30 days.";
    host.appendChild(heading);
  }
  const pick = state.discoverPick;
  rows.forEach((repo) => {
    const card = document.createElement("article");
    const selected = pick && pick.owner === repo.owner && pick.repo === repo.repo;
    card.className = "card repo-hit" + (selected ? " selected" : "");
    card.tabIndex = 0;
    const name = document.createElement("div");
    name.className = "card-name";
    name.textContent = repo.repo;
    const sub = document.createElement("div");
    sub.className = "card-sub";
    sub.textContent = `${repo.owner}/${repo.repo} · ★ ${Number(repo.stars || 0).toLocaleString()}`;
    const blurb = cleanDesc(repo.description);
    const desc = document.createElement("div");
    desc.className = "card-desc";
    if (blurb) desc.textContent = blurb;
    const meta = document.createElement("div");
    meta.className = "card-meta";
    const star = document.createElement("span");
    star.className = "badge";
    star.textContent = `★ ${Number(repo.stars || 0).toLocaleString()}`;
    meta.appendChild(star);
    const fork = document.createElement("span");
    fork.className = "badge";
    fork.textContent = `⑂ ${Number(repo.forks || 0).toLocaleString()}`;
    fork.title = "Forks";
    meta.appendChild(fork);
    const watch = document.createElement("span");
    watch.className = "badge";
    watch.title = "Watchers";
    watch.textContent = `👁 ${repo.watchers == null ? "–" : Number(repo.watchers).toLocaleString()}`;
    meta.appendChild(watch);
    if (repo.license) {
      const lic = document.createElement("span");
      lic.className = "badge";
      lic.textContent = repo.license;
      meta.appendChild(lic);
    }
    const parts = [
      makeIcon({ name: repo.repo, github_owner: repo.owner, github_repo: repo.repo }),
      name,
      sub,
    ];
    if (blurb) parts.push(desc);
    card.append(
      ...parts,
      meta
    );
    card.addEventListener("click", () => selectDiscover(repo));
    card.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") selectDiscover(repo);
    });
    host.appendChild(card);
  });
}

async function loadAssets(card, repo, btn, wantSource) {
  try {
    if (btn) btn.disabled = true;
    const rel = await invokeCmd("discover_assets", { owner: repo.owner, repo: repo.repo });
    const host = card.querySelector(".asset-list");
    host.innerHTML = "";
    if (wantSource) {
      const url = rel.source_zip_url;
      if (!url) {
        showError("No source zip on the latest release");
        return;
      }
      await beginDownload({
        url,
        filename: `${repo.repo}-${rel.tag || "source"}-src.zip`,
        owner: repo.owner,
        repo: repo.repo,
        description: repo.description,
        extract: true,
      });
      return;
    }
    (rel.assets || []).forEach((asset) => {
      const row = document.createElement("div");
      row.className = "asset-row" + (asset.recommended ? " recommended" : "");
      const grow = document.createElement("div");
      grow.className = "grow";
      grow.textContent = asset.name;
      const bits = document.createElement("span");
      bits.className = "hint";
      bits.textContent = `${formatBytes(asset.size)}${asset.recommended ? " · this OS" : ""}${asset.is_checksum ? " · checksum" : ""}`;
      const go = document.createElement("button");
      go.type = "button";
      go.className = asset.recommended ? "primary" : "ghost";
      go.textContent = "Download";
      go.disabled = !!asset.is_checksum;
      const archive = /\.(zip|tar\.gz|tgz|tar\.xz)$/i.test(asset.name);
      go.addEventListener("click", () => beginDownload({
        url: asset.url,
        filename: asset.name,
        owner: repo.owner,
        repo: repo.repo,
        description: repo.description,
        extract: archive,
      }));
      row.append(grow, bits, go);
      host.appendChild(row);
    });
    if (!(rel.assets || []).length) {
      const p = document.createElement("p");
      p.className = "hint";
      p.textContent = "No release assets. You can still download the source zip.";
      host.appendChild(p);
    }
  } catch (err) {
    const msg = err.message || String(err);
    if (/rate limit/i.test(msg) || err.status === 429) showRate(msg);
    else showError(msg);
  } finally {
    if (btn) btn.disabled = false;
  }
}

async function installDiscover(repo) {
  try {
    const rel = await invokeCmd("discover_assets", { owner: repo.owner, repo: repo.repo });
    const assets = (rel && rel.assets) || [];
    const rec = assets.find((a) => a.recommended && !a.is_checksum)
      || assets.find((a) => !a.is_checksum);
    if (rec) {
      const archive = /\.(zip|tar\.gz|tgz|tar\.xz)$/i.test(rec.name);
      await beginDownload({
        url: rec.url,
        filename: rec.name,
        owner: repo.owner,
        repo: repo.repo,
        description: repo.description,
        extract: archive,
      });
      return;
    }
    if (rel && rel.source_zip_url) {
      await beginDownload({
        url: rel.source_zip_url,
        filename: `${repo.repo}-${rel.tag || "source"}-src.zip`,
        owner: repo.owner,
        repo: repo.repo,
        description: repo.description,
        extract: true,
      });
      return;
    }
    showError("No installable release for this repository");
  } catch (err) {
    const msg = err.message || String(err);
    if (/rate limit/i.test(msg) || err.status === 429) showRate(msg);
    else showError(msg);
  }
}

async function beginDownload(args) {
  state.lastDownload = args;
  try {
    document.getElementById("dlBar").classList.remove("hidden");
    await invokeCmd("start_download", args);
    toast("Download started — it will stay untrusted");
    pollDownload();
  } catch (err) {
    const msg = err.message || String(err);
    if (/rate limit/i.test(msg) || err.status === 429) showRate(msg);
    else showError(msg);
  }
}

async function pollDownload() {
  if (state.dlTimer) clearInterval(state.dlTimer);
  const tick = async () => {
    try {
      const p = await invokeCmd("download_progress");
      const bar = document.getElementById("dlBar");
      const msg = document.getElementById("dlMsg");
      const bytes = document.getElementById("dlBytes");
      const fill = document.getElementById("dlFill");
      if (!bar) return;
      bar.classList.remove("hidden");
      msg.textContent = p.message || p.status || "";
      // A clone reports object or file counts (its message says which), not bytes.
      bytes.textContent = p.bytes && p.status !== "cloning" ? formatBytes(p.bytes) : "";
      const cs = p.checksum || "";
      const csEl = document.getElementById("dlChecksum");
      if (csEl) {
        csEl.textContent = cs === "verified" ? "SHA-256 verified"
          : cs === "unverified" ? "Checksum present — not verified"
          : cs === "mismatch" ? "SHA-256 mismatch"
          : cs === "pending" ? "Verifying SHA-256"
          : "";
      }
      bar.classList.toggle("warn", cs === "unverified" || cs === "mismatch");
      fill.style.width = p.total && p.bytes ? `${Math.min(100, (p.bytes / p.total) * 100)}%` : (p.status === "done" ? "100%" : (p.bytes ? "40%" : "8%"));
      if (p.status === "done") {
        clearInterval(state.dlTimer);
        state.dlTimer = null;
        if (cs === "unverified") showError("Checksum file was present but SHA-256 could not be verified. The download stayed untrusted.");
        else toast("Download indexed as untrusted");
        await loadTools();
      } else if (p.status === "error" || p.status === "cancelled") {
        clearInterval(state.dlTimer);
        state.dlTimer = null;
        if (p.status === "error") showError(p.message);
        else toast("Download cancelled");
      }
    } catch (err) {
      clearInterval(state.dlTimer);
      state.dlTimer = null;
      showError(err.message || String(err));
    }
  };
  await tick();
  state.dlTimer = setInterval(tick, 400);
}

async function runDiscoverSearch(ev) {
  if (ev) ev.preventDefault();
  const q = document.getElementById("discoverQ").value.trim();
  if (!q) {
    showError("Enter a search query");
    return;
  }
  hideRate();
  const seq = ++state.discoverSeq;
  state.discoverMode = "search";
  const host = document.getElementById("discoverResults");
  host.innerHTML = "<p class=\"hint\">Searching GitHub…</p>";
  try {
    const rows = await invokeCmd("discover_search", { q, category: state.discoverChip });
    if (seq !== state.discoverSeq) return;
    state.discoverHits = Array.isArray(rows) ? rows : [];
    if (state.discoverPick) {
      const still = state.discoverHits.some((r) => r.owner === state.discoverPick.owner && r.repo === state.discoverPick.repo);
      if (!still) state.discoverPick = null;
    }
    renderDiscoverResults(state.discoverHits);
    renderDetail();
    enrichWatchers(seq, state.discoverHits);
  } catch (err) {
    host.innerHTML = "<p class=\"hint discover-empty\">Search failed. Try again, or add a GitHub token in Settings if you hit the rate limit.</p>";
    const msg = err.message || String(err);
    if (/rate limit/i.test(msg) || err.status === 429) showRate(msg);
    else showError(msg);
  }
}

function applyLocalToggle() {
  const showLocal = state.config.github_only === false;
  const btn = document.getElementById("localToolsBtn");
  if (btn) {
    btn.classList.toggle("active", showLocal);
    btn.title = showLocal ? "Hide non-GitHub local tools" : "Show non-GitHub local tools";
  }
  const box = document.getElementById("optShowLocal");
  if (box) box.checked = showLocal;
  const only = document.getElementById("optGithubOnly");
  if (only) only.checked = !showLocal;
}

async function setShowLocal(show) {
  const prev = state.config.github_only;
  state.config.github_only = !show;
  applyLocalToggle();
  try {
    await invokeCmd("save_config", { config: state.config });
    if (show) await rescan();
    else await loadTools();
  } catch (e) {
    state.config.github_only = prev;
    applyLocalToggle();
    showError(e.message || String(e));
  }
}

function fillSettings() {
  const setCheck = (id, v) => { const n = el(id); if (n) n.checked = !!v; };
  const setVal = (id, v) => { const n = el(id); if (n) n.value = v || ""; };
  setCheck("optUnknown", state.config.include_unknown_executables);
  setCheck("optGithub", state.config.github_metadata);
  setCheck("optOtherGit", state.config.include_other_git);
  setCheck("optLocalApps", state.config.include_local_apps);
  applyLocalToggle();
  const roots = scanRoots();
  setVal("optRoots", (state.config.scan_roots && state.config.scan_roots.length
    ? state.config.scan_roots
    : roots).join("\n"));
  setVal("optDownloadDir", state.config.download_dir);
  setVal("optToken", state.config.github_token);
  renderAccentSwatches();
}

function openSettings() {
  setPane("settings");
  const roots = el("optRoots");
  if (roots) roots.focus();
}

async function loadConfig() {
  try {
    state.config = await invokeCmd("get_config");
    const stored = readStoredTheme();
    const theme = stored || state.config.theme || "system";
    state.config.theme = theme;
    applyTheme(theme);
    const accent = readStoredAccent() || state.config.accent || "terracotta";
    state.config.accent = accent;
    applyAccent(accent);
    if (state.config.github_only === undefined) state.config.github_only = true;
    fillSettings();
  } catch (err) {
    showError(`Could not load settings: ${err.message || err}`);
    applyTheme(readStoredTheme() || "system");
    applyAccent(readStoredAccent() || "terracotta");
  }
}

async function saveConfig() {
  const checked = (id) => { const n = el(id); return !!(n && n.checked); };
  state.config.include_unknown_executables = checked("optUnknown");
  state.config.github_metadata = checked("optGithub");
  const only = el("optGithubOnly");
  const showLocal = el("optShowLocal");
  if (only) state.config.github_only = !!only.checked;
  else state.config.github_only = !(showLocal && showLocal.checked);
  state.config.include_other_git = checked("optOtherGit");
  state.config.include_local_apps = checked("optLocalApps");
  applyLocalToggle();
  const rootsEl = el("optRoots");
  state.config.scan_roots = rootsEl
    ? rootsEl.value.split("\n").map((s) => s.trim()).filter(Boolean)
    : (state.config.scan_roots || []);
  const dl = el("optDownloadDir");
  state.config.download_dir = dl && dl.value.trim() ? dl.value.trim() : null;
  const tok = el("optToken");
  state.config.github_token = tok ? tok.value.trim() : (state.config.github_token || "");
  const accent = state.config.accent || readStoredAccent() || "terracotta";
  state.config.accent = accent;
  writeStoredAccent(accent);
  applyAccent(accent);
  try {
    await invokeCmd("save_config", { config: state.config });
    toast("Settings saved");
    setPane("grid");
    await rescan();
  } catch (err) {
    showError(`Could not save settings: ${err.message || err}`);
  }
}

function toggleTheme() {
  const cur = document.documentElement.getAttribute("data-theme") === "dark" ? "dark" : "light";
  const next = cur === "dark" ? "light" : "dark";
  applyTheme(next);
  persistTheme(next);
}

function fuzzy(hay, needle) {
  const h = String(hay || "").toLowerCase();
  const n = String(needle || "").toLowerCase();
  if (!n) return true;
  if (h.includes(n)) return true;
  let i = 0;
  for (const c of h) {
    if (c === n[i]) i += 1;
    if (i >= n.length) return true;
  }
  return false;
}

function openPalette() {
  const pal = document.getElementById("palette");
  pal.classList.remove("hidden");
  const input = document.getElementById("paletteInput");
  input.value = "";
  state.paletteIndex = 0;
  renderPalette();
  input.focus();
}

function closePalette() {
  document.getElementById("palette").classList.add("hidden");
}

function renderPalette() {
  const q = document.getElementById("paletteInput").value;
  const hits = (state.allTools.length ? state.allTools : state.tools).filter((t) =>
    fuzzy(t.name, q) || fuzzy(t.path, q) || (t.tags || []).some((tag) => fuzzy(tag, q))
  ).slice(0, 12);
  state.paletteHits = hits;
  if (state.paletteIndex >= hits.length) state.paletteIndex = Math.max(0, hits.length - 1);
  const list = document.getElementById("paletteList");
  list.innerHTML = "";
  hits.forEach((tool, i) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "palette-item" + (i === state.paletteIndex ? " active" : "");
    b.innerHTML = `<span class="card-icon" style="width:28px;height:28px;background:${hue(tool.id)};font-size:11px">${escapeHtml(initials(tool.name))}</span><span>${escapeHtml(tool.name)}</span><span class="sub">${escapeHtml(runtimeLabel(tool))}</span>`;
    b.addEventListener("click", () => { closePalette(); tryLaunch(tool); });
    list.appendChild(b);
  });
}

async function checkUpdates() {
  try {
    toast("Checking remotes…");
    const n = await invokeCmd("check_updates");
    const marked = typeof n === "number" ? n : Number(n) || 0;
    toast(marked ? `Needs update: ${marked} tools` : "No git updates found");
    await loadTools();
  } catch (err) {
    showError(err.message || String(err));
  }
}

async function boot() {
  state.view = readView();
  applyView(state.view);
  applyTheme(readStoredTheme() || "system");
  applyAccent(readStoredAccent() || "terracotta");
  await loadConfig();
  await loadTools();
  const s = await loadStatus();
  if (s && s.status === "scanning") {
    await pollUntilIdle();
    return;
  }
  if (!state.tools.length) {
    await rescan();
  }
}

function bind() {
  window.__gdBound = true;
  document.documentElement.setAttribute("data-js", "1");
  const stamp = el("buildStamp");
  if (stamp) stamp.textContent = `v${BUILD} · Local GitHub tools`;
  mountIcons();
  const nav = el("nav");
  if (nav) {
    nav.addEventListener("click", (ev) => {
      const btn = ev.target.closest("button, a");
      if (!btn || !nav.contains(btn)) return;
      ev.preventDefault();
      ev.stopPropagation();
      const dest = btn.getAttribute("data-nav");
      if (dest === "discover" || btn.id === "discoverNav") {
        setPane("discover");
        return;
      }
      if (dest === "settings" || btn.id === "settingsNav") {
        openSettings();
        return;
      }
      const filter = btn.getAttribute("data-filter");
      if (filter) applyNavFilter(filter);
    });
  }
  const search = el("search");
  if (search) {
    search.addEventListener("input", () => {
      if (state.pane === "discover") {
        const dq = el("discoverQ");
        if (dq) dq.value = search.value;
        return;
      }
      state.query = search.value;
      state.tools = filterToolList(state.allTools, state.filter, state.query);
      renderGrid();
      loadTools();
    });
    search.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter" && state.pane === "discover") {
        ev.preventDefault();
        const dq = el("discoverQ");
        if (dq) dq.value = search.value;
        runDiscoverSearch();
      }
    });
  }
  onClick("rescan", rescan);
  onClick("emptyRescan", rescan);
  onClick("themeBtn", toggleTheme);
  onClick("updatesBtn", checkUpdates);
  onClick("settingsBtn", (ev) => { if (ev && ev.preventDefault) ev.preventDefault(); openSettings(); });
  onClick("emptyConfigure", (ev) => { if (ev && ev.preventDefault) ev.preventDefault(); openSettings(); });
  onClick("settingsClose", (ev) => { if (ev && ev.preventDefault) ev.preventDefault(); setPane("grid"); });
  onClick("settingsSave", saveConfig);
  const localBtn = document.getElementById("localToolsBtn");
  if (localBtn) {
    localBtn.onclick = () => setShowLocal(state.config.github_only !== false);
  }
  const form = el("discoverForm");
  if (form) form.addEventListener("submit", runDiscoverSearch);
  const chips = el("discoverChips");
  if (chips) {
    chips.addEventListener("click", (ev) => {
      const chip = ev.target.closest("button[data-chip]");
      if (!chip) return;
      state.discoverChip = chip.getAttribute("data-chip");
      chips.querySelectorAll("button").forEach((b) => b.classList.toggle("active", b === chip));
      const dq = el("discoverQ");
      if (dq && dq.value.trim()) runDiscoverSearch();
      else loadTrending();
    });
  }
  onClick("rateDismiss", hideRate);
  onClick("dlCancel", () => {
    invokeCmd("cancel_download").then(() => toast("Cancel requested")).catch((e) => showError(e.message));
  });
  onClick("dlRetry", () => {
    if (state.lastDownload) beginDownload(state.lastDownload);
  });
  onClick("errorDismiss", clearError);
  onClick("viewGrid", () => applyView("grid"));
  onClick("viewList", () => applyView("list"));
  onClick("closeDetail", closeDetail);
  onClick("modalCancel", () => { const m = el("modal"); if (m) m.classList.add("hidden"); });
  onClick("modalOk", confirmLaunch);
  const palIn = el("paletteInput");
  if (palIn) palIn.addEventListener("input", () => {
    state.paletteIndex = 0;
    renderPalette();
  });
  document.addEventListener("click", (ev) => {
    if (!ev.target.closest("#menu")) hideMenu();
  });
  try {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onScheme = () => {
      const t = state.config.theme || readStoredTheme() || "system";
      if (t === "system") applyTheme("system");
    };
    if (mq.addEventListener) mq.addEventListener("change", onScheme);
    else if (mq.addListener) mq.addListener(onScheme);
  } catch (e) { /* no matchMedia */ }
  document.addEventListener("keydown", (ev) => {
    const palOpen = !document.getElementById("palette").classList.contains("hidden");
    if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "k") {
      ev.preventDefault();
      if (palOpen) closePalette();
      else openPalette();
      return;
    }
    if (palOpen) {
      if (ev.key === "Escape") { ev.preventDefault(); closePalette(); return; }
      if (ev.key === "ArrowDown") {
        ev.preventDefault();
        state.paletteIndex = Math.min(state.paletteIndex + 1, Math.max(0, state.paletteHits.length - 1));
        renderPalette();
        return;
      }
      if (ev.key === "ArrowUp") {
        ev.preventDefault();
        state.paletteIndex = Math.max(0, state.paletteIndex - 1);
        renderPalette();
        return;
      }
      if (ev.key === "Enter") {
        ev.preventDefault();
        const tool = state.paletteHits[state.paletteIndex];
        closePalette();
        if (tool) tryLaunch(tool);
        return;
      }
    }
    if (ev.key === "/" && search && document.activeElement !== search && document.activeElement.tagName !== "TEXTAREA" && document.activeElement.tagName !== "INPUT") {
      ev.preventDefault();
      search.focus();
    }
    if (ev.key === "Escape") {
      hideMenu();
      closePalette();
      const modal = el("modal");
      if (modal) modal.classList.add("hidden");
      if (state.pane !== "grid") setPane("grid");
      state.selected = null;
      if (search) search.blur();
      renderDetail();
      renderGrid();
    }
    if (ev.key === "Enter" && state.selected && document.activeElement !== search && document.activeElement.tagName !== "INPUT") {
      tryLaunch(state.selected);
    }
  });
}

try {
  bind();
  boot().catch((e) => showError(e && e.message ? e.message : String(e)));
  setInterval(loadStatus, 4000);
} catch (e) {
  const banner = el("errorBanner");
  const text = el("errorText");
  if (text) text.textContent = String(e);
  if (banner) banner.classList.remove("hidden");
}

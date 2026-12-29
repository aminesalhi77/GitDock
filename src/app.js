/* GitDock UI — no framework. */
const ICONS = {
  grid: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/></svg>',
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
  play: '<svg viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20 6 4"/></svg>',
};

const PALETTE = ["#c45c26", "#8c4a2f", "#b0892e", "#3f6f5a", "#3d5a73", "#6b4c7a", "#a34b1f", "#5c6b4a"];
const THEME_KEY = "gitdock.theme";

const state = {
  tools: [],
  filter: "all",
  query: "",
  selected: null,
  pendingLaunch: null,
  lastStatus: null,
  config: { include_unknown_executables: false, github_metadata: false, theme: "system", scan_roots: [] },
};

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
  } catch {
    /* private mode */
  }
  return null;
}

function writeStoredTheme(theme) {
  try {
    localStorage.setItem(THEME_KEY, theme);
  } catch {
    /* private mode */
  }
}

function resolvedDark(theme) {
  const mode = theme || "system";
  return (
    mode === "dark" ||
    (mode === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches)
  );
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

function isTauri() {
  return !!(window.__TAURI_INTERNALS__ || (window.__TAURI__ && window.__TAURI__.core));
}

async function invokeCmd(cmd, args = {}) {
  if (isTauri()) {
    const invoke = window.__TAURI__.core.invoke;
    try {
      return await invoke(cmd, args);
    } catch (e) {
      const msg = typeof e === "string" ? e : (e && e.message) || String(e);
      const err = new Error(msg);
      if (msg.indexOf("untrusted:") === 0 || msg.indexOf("confirmation") !== -1) err.status = 403;
      if (msg === "unknown tool") err.status = 404;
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
    case "forget_tool":
      return json("/api/forget", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_folder":
      return json("/api/open-folder", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_readme":
      return json("/api/open-readme", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "open_github":
      return json("/api/open-github", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id: args.id }) });
    case "tool_icon":
      return `/api/icon?id=${encodeURIComponent(args.id)}`;
    default:
      throw new Error(`unknown command ${cmd}`);
  }
}

async function apiFetch(path, opts) {
  const res = await fetch(path, opts);
  const text = await res.text();
  let data = null;
  try { data = text ? JSON.parse(text) : null; } catch { data = { error: text }; }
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

function scanRoots() {
  if (state.lastStatus && state.lastStatus.roots && state.lastStatus.roots.length) {
    return state.lastStatus.roots;
  }
  if (state.config.scan_roots && state.config.scan_roots.length) {
    return state.config.scan_roots;
  }
  return [];
}

function renderEmpty() {
  const empty = document.getElementById("empty");
  const rootsEl = document.getElementById("emptyRoots");
  const label = document.getElementById("emptyRootsLabel");
  const configure = document.getElementById("emptyConfigure");
  empty.classList.remove("hidden");
  const titles = {
    favorites: ["No favorites", "Star a tool from the detail panel or the context menu."],
    untrusted: ["Nothing untrusted", "Low-confidence binaries appear here when unknown executables are enabled."],
    "needs-update": ["No updates", "Enable GitHub metadata in Settings to compare remote activity."],
    cli: ["No CLI tools", "Terminal launchers show up here after a scan finds scripts or binaries."],
    gui: ["No GUI tools", "Desktop apps and windows launchers appear here."],
    appimages: ["No AppImages", "Drop an AppImage into Downloads or another scan root, then Rescan."],
    repos: ["No repos", "GitHub clones under your scan roots appear here."],
  };
  const scanning = state.lastStatus && state.lastStatus.status === "scanning";
  if (titles[state.filter]) {
    document.getElementById("emptyTitle").textContent = titles[state.filter][0];
    document.getElementById("emptyBody").textContent = titles[state.filter][1];
    rootsEl.classList.add("hidden");
    label.classList.add("hidden");
    configure.classList.add("hidden");
    return;
  }
  document.getElementById("emptyTitle").textContent = scanning ? "Scanning…" : "No tools yet";
  document.getElementById("emptyBody").textContent = scanning
    ? "GitDock is reading metadata under these folders. Nothing is executed during a scan."
    : "GitDock looks through these folders for GitHub clones, AppImages, scripts, and desktop entries. Add another root or drop a repo into Projects, src, or Downloads, then Rescan.";
  const roots = scanRoots();
  rootsEl.innerHTML = "";
  if (roots.length) {
    roots.forEach((r) => {
      const li = document.createElement("li");
      li.textContent = r;
      rootsEl.appendChild(li);
    });
    rootsEl.classList.remove("hidden");
    label.classList.remove("hidden");
  } else {
    rootsEl.classList.add("hidden");
    label.classList.add("hidden");
  }
  configure.classList.remove("hidden");
}

function renderGrid() {
  const grid = document.getElementById("grid");
  const empty = document.getElementById("empty");
  grid.innerHTML = "";
  if (!state.tools.length) {
    renderEmpty();
    return;
  }
  empty.classList.add("hidden");
  state.tools.forEach((tool) => {
    const el = document.createElement("article");
    el.className = "card" + (state.selected && state.selected.id === tool.id ? " selected" : "");
    el.tabIndex = 0;
    const icon = document.createElement("div");
    icon.className = "card-icon";
    icon.style.background = hue(tool.id);
    if (tool.icon_path) {
      const img = document.createElement("img");
      img.alt = "";
      img.src = `/api/icon?id=${encodeURIComponent(tool.id)}`;
      invokeCmd("tool_icon", { id: tool.id }).then((src) => { if (src) img.src = src; }).catch(() => {});
      img.addEventListener("error", () => { img.remove(); icon.textContent = initials(tool.name); });
      icon.appendChild(img);
    } else {
      icon.textContent = initials(tool.name);
    }
    const name = document.createElement("div");
    name.className = "card-name";
    name.textContent = tool.name;
    const meta = document.createElement("div");
    meta.className = "card-meta";
    const badge = document.createElement("span");
    badge.className = "badge";
    badge.textContent = tool.kind;
    meta.appendChild(badge);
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
    el.append(icon, name, meta);
    el.addEventListener("click", () => select(tool));
    el.addEventListener("dblclick", () => tryLaunch(tool));
    el.addEventListener("contextmenu", (ev) => { ev.preventDefault(); select(tool); showMenu(ev.clientX, ev.clientY, tool); });
    el.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter") tryLaunch(tool);
    });
    grid.appendChild(el);
  });
}

function select(tool) {
  state.selected = tool;
  renderGrid();
  renderDetail();
}

function renderDetail() {
  const pane = document.getElementById("detail");
  const body = document.getElementById("detailBody");
  const tool = state.selected;
  if (!tool) {
    pane.classList.add("hidden");
    return;
  }
  pane.classList.remove("hidden");
  const gh = tool.github_owner && tool.github_repo
    ? `<a href="${escapeHtml(tool.remote_url || `https://github.com/${tool.github_owner}/${tool.github_repo}`)}" target="_blank" rel="noreferrer">${escapeHtml(tool.github_owner)}/${escapeHtml(tool.github_repo)}</a>`
    : "<span class='muted'>No GitHub link</span>";
  body.innerHTML = `
    <div class="card-icon" style="background:${hue(tool.id)};width:64px;height:64px;border-radius:14px;display:grid;place-items:center;font-size:20px;font-weight:700;color:#fffefb">${escapeHtml(initials(tool.name))}</div>
    <h2>${escapeHtml(tool.name)}</h2>
    <div class="path">${escapeHtml(tool.path)}</div>
    <p>${escapeHtml(tool.description || "No description")}</p>
    <div class="card-meta"><span class="badge">${escapeHtml(tool.kind)}</span><span class="badge">${escapeHtml(tool.launch_mode)}</span><span class="badge">${Number(tool.confidence_score).toFixed(2)}</span></div>
    <p>${gh}</p>
    <div class="actions">
      <button type="button" class="primary" id="dLaunch"><span class="ico" data-icon="play"></span>Launch</button>
      <button type="button" class="ghost" id="dPin">Create desktop icon</button>
      <button type="button" class="ghost" id="dFav">${tool.favorite ? "Remove favorite" : "Add favorite"}</button>
    </div>
    <p class="hint" style="margin-top:16px">Tags: ${escapeHtml((tool.tags || []).join(", ") || "none")}</p>
  `;
  mountIcons(body);
  document.getElementById("dLaunch").onclick = () => tryLaunch(tool);
  document.getElementById("dPin").onclick = () => pin(tool);
  document.getElementById("dFav").onclick = () => favorite(tool);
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
    ["Open folder", () => post("open-folder", tool)],
    ["Open README", () => post("open-readme", tool)],
    ["Open GitHub", () => post("open-github", tool)],
    ["Create desktop icon", () => pin(tool)],
    [tool.favorite ? "Remove favorite" : "Toggle favorite", () => favorite(tool)],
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
  document.getElementById("menu").classList.add("hidden");
}

async function post(name, tool, extra = {}) {
  const map = {
    launch: "launch_tool",
    pin: "pin_tool",
    favorite: "set_favorite",
    forget: "forget_tool",
    "open-folder": "open_folder",
    "open-readme": "open_readme",
    "open-github": "open_github",
  };
  return invokeCmd(map[name] || name, { id: tool.id, ...extra });
}

async function tryLaunch(tool) {
  try {
    await invokeCmd("launch_tool", { id: tool.id, confirm: false });
  } catch (err) {
    if (err.status === 403) {
      state.pendingLaunch = tool;
      document.getElementById("modalCmd").textContent = tool.launch_command || "(open README / GitHub)";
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
    await loadTools();
  } catch (err) {
    showError(err.message);
  }
}

async function pin(tool) {
  try {
    const r = await invokeCmd("pin_tool", { id: tool.id });
    const path = typeof r === "string" ? r : (r && r.path) || r;
    alert(`Desktop entry written to ${path}`);
  } catch (err) {
    showError(err.message);
  }
}

async function favorite(tool) {
  try {
    await invokeCmd("set_favorite", { id: tool.id });
    await loadTools();
  } catch (err) {
    showError(err.message);
  }
}

async function forget(tool) {
  if (!confirm(`Forget ${tool.name}? It will be hidden from future scans.`)) return;
  try {
    await invokeCmd("forget_tool", { id: tool.id });
    state.selected = null;
    await loadTools();
  } catch (err) {
    showError(err.message);
  }
}

async function loadTools() {
  try {
    state.tools = await invokeCmd("list_tools", { q: state.query, filter: state.filter });
    if (state.selected) {
      state.selected = state.tools.find((t) => t.id === state.selected.id) || null;
    }
    renderGrid();
    renderDetail();
  } catch (err) {
    showError(`Could not load tools: ${err.message || err}`);
    state.tools = [];
    renderGrid();
    renderDetail();
  }
}

async function loadStatus() {
  try {
    const s = await invokeCmd("get_status");
    state.lastStatus = s;
    const dot = document.querySelector(".status .dot");
    document.getElementById("statusText").textContent = s.message || s.status;
    dot.className = "dot " + (s.status || "idle");
    if (s.status === "error" || s.error) {
      showError(s.error || s.message || "Scan failed");
    }
    if (!state.tools.length) renderGrid();
    return s;
  } catch (err) {
    const dot = document.querySelector(".status .dot");
    document.getElementById("statusText").textContent = "IPC error";
    if (dot) dot.className = "dot error";
    showError(`Could not reach GitDock: ${err.message || err}`);
    return null;
  }
}

async function rescan() {
  try {
    await invokeCmd("scan_now");
    await pollUntilIdle();
  } catch (err) {
    showError(`Scan failed: ${err.message || err}`);
  }
}

async function pollUntilIdle() {
  for (let i = 0; i < 120; i += 1) {
    const s = await loadStatus();
    if (!s) return;
    if (s.status !== "scanning") {
      if (s.status !== "error" && !s.error) clearError();
      await loadTools();
      return;
    }
    await new Promise((r) => setTimeout(r, 400));
  }
  showError("Scan is taking longer than expected. Try Rescan.");
}

function fillSettings() {
  document.getElementById("optUnknown").checked = !!state.config.include_unknown_executables;
  document.getElementById("optGithub").checked = !!state.config.github_metadata;
  const roots = scanRoots();
  document.getElementById("optRoots").value = (state.config.scan_roots && state.config.scan_roots.length
    ? state.config.scan_roots
    : roots).join("\n");
}

function openSettings() {
  fillSettings();
  document.getElementById("settings").classList.remove("hidden");
  const roots = document.getElementById("optRoots");
  if (roots) roots.focus();
}

async function loadConfig() {
  try {
    state.config = await invokeCmd("get_config");
    const stored = readStoredTheme();
    const theme = stored || state.config.theme || "system";
    state.config.theme = theme;
    applyTheme(theme);
    fillSettings();
  } catch (err) {
    showError(`Could not load settings: ${err.message || err}`);
    applyTheme(readStoredTheme() || "system");
  }
}

async function saveConfig() {
  state.config.include_unknown_executables = document.getElementById("optUnknown").checked;
  state.config.github_metadata = document.getElementById("optGithub").checked;
  state.config.scan_roots = document.getElementById("optRoots").value
    .split("\n")
    .map((s) => s.trim())
    .filter(Boolean);
  try {
    await invokeCmd("save_config", { config: state.config });
    document.getElementById("settings").classList.add("hidden");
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

async function boot() {
  applyTheme(readStoredTheme() || "system");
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
  mountIcons();
  document.getElementById("nav").addEventListener("click", (ev) => {
    const btn = ev.target.closest("button[data-filter]");
    if (!btn) return;
    state.filter = btn.getAttribute("data-filter");
    document.querySelectorAll("#nav button").forEach((b) => b.classList.toggle("active", b === btn));
    loadTools();
  });
  const search = document.getElementById("search");
  search.addEventListener("input", () => {
    state.query = search.value;
    loadTools();
  });
  document.getElementById("rescan").onclick = rescan;
  document.getElementById("emptyRescan").onclick = rescan;
  document.getElementById("emptyConfigure").onclick = openSettings;
  document.getElementById("themeBtn").onclick = toggleTheme;
  document.getElementById("settingsBtn").onclick = openSettings;
  document.getElementById("settingsClose").onclick = () => document.getElementById("settings").classList.add("hidden");
  document.getElementById("settingsSave").onclick = saveConfig;
  document.getElementById("errorDismiss").onclick = clearError;
  document.getElementById("closeDetail").onclick = () => { state.selected = null; renderDetail(); renderGrid(); };
  document.getElementById("modalCancel").onclick = () => document.getElementById("modal").classList.add("hidden");
  document.getElementById("modalOk").onclick = confirmLaunch;
  document.addEventListener("click", (ev) => {
    if (!ev.target.closest("#menu")) hideMenu();
  });
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
    const t = state.config.theme || readStoredTheme() || "system";
    if (t === "system") applyTheme("system");
  });
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "/" && document.activeElement !== search) {
      ev.preventDefault();
      search.focus();
    }
    if (ev.key === "Escape") {
      hideMenu();
      document.getElementById("modal").classList.add("hidden");
      document.getElementById("settings").classList.add("hidden");
      state.selected = null;
      search.blur();
      renderDetail();
      renderGrid();
    }
    if (ev.key === "Enter" && state.selected && document.activeElement !== search) {
      tryLaunch(state.selected);
    }
  });
}

bind();
boot();
setInterval(loadStatus, 4000);

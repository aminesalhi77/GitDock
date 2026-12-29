/* GitDock boot — ES5. Theme, icons, exclusive panes, cards, launch. */
(function () {
  try {
    document.documentElement.setAttribute("data-js", "1");
  } catch (e0) {}

  if (!Element.prototype.closest) {
    Element.prototype.closest = function (sel) {
      var node = this;
      while (node && node.nodeType === 1) {
        if (node.matches && node.matches(sel)) return node;
        if (node.msMatchesSelector && node.msMatchesSelector(sel)) return node;
        node = node.parentElement;
      }
      return null;
    };
  }

  var t = null;
  var a = null;
  try {
    t = localStorage.getItem("gitdock.theme");
    a = localStorage.getItem("gitdock.accent");
  } catch (e1) {}
  var dark =
    t === "dark" ||
    ((t === null || t === "system") &&
      window.matchMedia &&
      window.matchMedia("(prefers-color-scheme: dark)").matches);
  if (t === "light") dark = false;
  document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
  var accents = ["terracotta", "ocean", "forest", "amber", "violet", "slate", "system"];
  if (!a || accents.indexOf(a) === -1) a = "terracotta";
  document.documentElement.setAttribute("data-accent", a);

  var ICONS = {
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
    play: '<svg viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20 6 4"/></svg>'
  };

  var allTools = [];
  var shownTools = [];
  var currentPane = "grid";
  var currentFilter = "all";
  var viewMode = "grid";
  var selectedId = null;
  var pendingLaunch = null;
  var pendingDiscover = null;
  var discoverHits = [];
  var discoverChip = "all";
  var configCache = { github_only: true };
  var configReady = false;

  function gd(id) {
    return document.getElementById(id);
  }

  function setHidden(id, yes) {
    var n = gd(id);
    if (!n || !n.classList) return;
    if (yes) n.classList.add("hidden");
    else n.classList.remove("hidden");
  }

  function clearHash() {
    try {
      if (location.hash === "#discover" || location.hash === "#settingsView") {
        if (history.replaceState) history.replaceState(null, "", location.pathname + location.search);
        else location.hash = "";
      }
    } catch (e) {}
  }

  function mountIcons(root) {
    var nodes = (root || document).querySelectorAll(".ico[data-icon]");
    var i;
    for (i = 0; i < nodes.length; i++) {
      var name = nodes[i].getAttribute("data-icon");
      if (ICONS[name]) nodes[i].innerHTML = ICONS[name];
    }
  }

  function setNavActive() {
    var items = document.querySelectorAll("#nav [data-nav], #nav [data-filter]");
    var i;
    for (i = 0; i < items.length; i++) {
      var b = items[i];
      var navName = b.getAttribute("data-nav");
      var on = navName
        ? navName === currentPane
        : currentPane === "grid" && b.getAttribute("data-filter") === currentFilter;
      if (b.classList) {
        if (on) b.classList.add("active");
        else b.classList.remove("active");
      }
    }
    var sb = gd("settingsBtn");
    if (sb && sb.classList) {
      if (currentPane === "settings") sb.classList.add("active");
      else sb.classList.remove("active");
    }
  }

  function setPane(name) {
    currentPane = name || "grid";
    setHidden("discover", currentPane !== "discover");
    setHidden("settingsView", currentPane !== "settings");
    if (currentPane === "grid") {
      clearHash();
      var grid = gd("grid");
      var has = grid && grid.children && grid.children.length;
      setHidden("grid", !has);
      setHidden("empty", !!has);
    } else {
      setHidden("grid", true);
      setHidden("empty", true);
      if (currentPane === "settings") {
        var paneOff = gd("detail");
        if (paneOff && paneOff.classList) paneOff.classList.remove("open");
      }
    }
    setNavActive();
  }

  function invoke(cmd, args) {
    var g = window.__TAURI__ || {};
    var internals = window.__TAURI_INTERNALS__ || {};
    var fn =
      (g.core && g.core.invoke) ||
      g.invoke ||
      (g.tauri && g.tauri.invoke) ||
      internals.invoke;
    if (typeof fn === "function") {
      try {
        var r = fn(cmd, args || {});
        if (r && typeof r.then === "function") return r;
        return Promise.resolve(r);
      } catch (err) {
        return Promise.reject(err);
      }
    }
    return httpInvoke(cmd, args || {});
  }

  function parseJson(res) {
    return res.text().then(function (text) {
      var data = null;
      try {
        data = text ? JSON.parse(text) : null;
      } catch (err) {
        data = { error: text };
      }
      if (!res.ok) {
        throw new Error((data && data.error) || res.statusText || "request failed");
      }
      return data;
    });
  }

  function httpInvoke(cmd, args) {
    if (typeof fetch !== "function") {
      return Promise.reject(new Error("GitDock backend is not running"));
    }
    if (cmd === "scan_now") return fetch("/api/scan", { method: "POST" }).then(parseJson);
    if (cmd === "list_tools") {
      return fetch(
        "/api/tools?q=" +
          encodeURIComponent((args && args.q) || "") +
          "&filter=" +
          encodeURIComponent((args && args.filter) || "all")
      ).then(parseJson);
    }
    if (cmd === "get_status") return fetch("/api/status").then(parseJson);
    if (cmd === "get_config") return fetch("/api/config").then(parseJson);
    if (cmd === "save_config") {
      return fetch("/api/config", {
        method: "PUT",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(args.config)
      }).then(parseJson);
    }
    if (cmd === "launch_tool") {
      return fetch("/api/launch", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ id: args.id, confirm: !!args.confirm })
      }).then(parseJson);
    }
    if (cmd === "tool_icon") {
      return Promise.resolve("/api/icon?id=" + encodeURIComponent(args.id));
    }
    if (cmd === "discover_search") {
      return fetch(
        "/api/discover?q=" +
          encodeURIComponent((args && args.q) || "") +
          "&category=" +
          encodeURIComponent((args && args.category) || "all")
      ).then(parseJson);
    }
    if (cmd === "discover_assets") {
      return fetch(
        "/api/discover/assets?owner=" +
          encodeURIComponent((args && args.owner) || "") +
          "&repo=" +
          encodeURIComponent((args && args.repo) || "")
      ).then(parseJson);
    }
    if (cmd === "start_download") {
      return fetch("/api/discover/download", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          url: args.url,
          filename: args.filename,
          owner: args.owner,
          repo: args.repo,
          description: args.description || null,
          extract: !!args.extract
        })
      }).then(parseJson);
    }
    return Promise.reject(new Error("GitDock backend is not running"));
  }

  function showError(msg) {
    var banner = gd("errorBanner");
    var el = gd("errorText");
    if (el) el.textContent = String(msg || "");
    if (banner && banner.classList) banner.classList.remove("hidden");
  }

  function setStatus(text, cls) {
    var st = gd("statusText");
    if (st) st.textContent = text;
    var dot = document.querySelector(".status .dot");
    if (dot) dot.className = "dot " + (cls || "idle");
  }

  function cleanDesc(s) {
    var x = String(s || "");
    x = x.replace(/<<<<<<<[^\n]*\n?/g, "").replace(/^=======\s*$/gm, "").replace(/>>>>>>>[^\n]*\n?/g, "");
    x = x.replace(/<[^>]+>/g, " ");
    x = x.replace(/!\[[^\]]*\]\([^)]*\)/g, "");
    x = x.replace(/\[([^\]]+)\]\([^)]*\)/g, "$1");
    x = x.replace(/\[![^\]]*/g, "");
    x = x.replace(/https?:\/\/\S+/g, "");
    x = x.replace(/[#*_>`|]+/g, " ");
    x = x.replace(/\s+/g, " ").replace(/^\s+|\s+$/g, "");
    if (x.length > 140) x = x.slice(0, 137) + "…";
    return x;
  }

  function initials(name) {
    var parts = String(name || "?").replace(/^\s+|\s+$/g, "").split(/[\s._-]+/);
    var a = (parts[0] || "?").slice(0, 1);
    var b = (parts[1] || "").slice(0, 1);
    return (a + b).toUpperCase();
  }

  function makeIconEl(tool, size) {
    var icon = document.createElement("div");
    icon.className = "card-icon fallback";
    if (size) {
      icon.style.width = size;
      icon.style.height = size;
    }
    icon.innerHTML = "";
    var span = document.createElement("span");
    span.className = "mono";
    span.textContent = initials(tool.name);
    icon.appendChild(span);
    if (!(tool.icon_path && tool.id)) return icon;
    icon.classList.add("is-icon-loading");
    var img = new Image();
    img.alt = "";
    var done = false;
    function finish(ok) {
      if (done) return;
      done = true;
      icon.classList.remove("is-icon-loading");
      if (!ok) return;
      icon.classList.remove("fallback");
      icon.innerHTML = "";
      img.style.opacity = "0";
      icon.appendChild(img);
      requestAnimationFrame(function () { img.style.opacity = "1"; });
    }
    var timer = setTimeout(function () { finish(false); }, 4000);
    img.onload = function () { clearTimeout(timer); finish(true); };
    img.onerror = function () { clearTimeout(timer); finish(false); };
    img.src = "/api/icon?id=" + encodeURIComponent(tool.id);
    return icon;
  }

  function updateCounts(list) {
    var n = {
      all: list.length,
      favorites: 0,
      cli: 0,
      gui: 0,
      appimages: 0,
      repos: 0,
      "needs-update": 0,
      untrusted: 0
    };
    var i;
    for (i = 0; i < list.length; i++) {
      var t = list[i];
      if (t.favorite) n.favorites += 1;
      if (t.launch_mode === "terminal") n.cli += 1;
      if (t.launch_mode === "gui") n.gui += 1;
      if (t.kind === "appimage") n.appimages += 1;
      if (t.kind === "repo") n.repos += 1;
      if (!t.trusted) n.untrusted += 1;
      if (t.tags && t.tags.indexOf("needs-update") >= 0) n["needs-update"] += 1;
    }
    var nodes = document.querySelectorAll(".nav-count");
    for (i = 0; i < nodes.length; i++) {
      var key = nodes[i].getAttribute("data-count");
      nodes[i].textContent = n[key] || 0;
    }
  }

  function applyViewButtons() {
    var g = gd("viewGrid");
    var l = gd("viewList");
    if (g && g.classList) {
      if (viewMode === "grid") g.classList.add("active");
      else g.classList.remove("active");
    }
    if (l && l.classList) {
      if (viewMode === "list") l.classList.add("active");
      else l.classList.remove("active");
    }
  }

  function paintTools(rows) {
    shownTools = rows || [];
    var grid = gd("grid");
    if (!grid) return;
    grid.innerHTML = "";
    grid.className = viewMode === "list" ? "list" : "grid";
    applyViewButtons();
    if (currentPane !== "grid") {
      setHidden("grid", true);
      setHidden("empty", true);
      return;
    }
    if (!shownTools.length) {
      setHidden("grid", true);
      setHidden("empty", false);
      return;
    }
    setHidden("empty", true);
    setHidden("grid", false);
    var i;
    for (i = 0; i < shownTools.length; i++) {
      var tool = shownTools[i];
      var selected = selectedId && tool.id === selectedId;
      if (viewMode === "list") {
        var row = document.createElement("article");
        row.className = "row" + (selected ? " selected" : "");
        row.setAttribute("data-tool-id", tool.id);
        var body = document.createElement("div");
        body.className = "row-body";
        var nm = document.createElement("div");
        nm.className = "card-name";
        nm.textContent = tool.name || "tool";
        var path = document.createElement("div");
        path.className = "row-path";
        path.textContent = tool.path || "";
        body.appendChild(nm);
        body.appendChild(path);
        var go = document.createElement("button");
        go.type = "button";
        go.className = "primary row-launch";
        go.setAttribute("data-launch", tool.id);
        go.textContent = canLaunch(tool) ? "Launch" : "Inspect";
        row.appendChild(makeIconEl(tool, "36px"));
        row.appendChild(body);
        row.appendChild(go);
        grid.appendChild(row);
      } else {
        var card = document.createElement("article");
        card.className = "card" + (selected ? " selected" : "");
        card.setAttribute("data-tool-id", tool.id);
        var name = document.createElement("div");
        name.className = "card-name";
        name.textContent = tool.name || "tool";
        var sub = document.createElement("div");
        sub.className = "card-sub";
        sub.textContent = tool.github_owner && tool.github_repo
          ? tool.github_owner + "/" + tool.github_repo
          : (tool.path || "");
        card.appendChild(makeIconEl(tool));
        card.appendChild(name);
        card.appendChild(sub);
        var blurb = cleanDesc(tool.description);
        if (blurb) {
          var desc = document.createElement("div");
          desc.className = "card-desc";
          desc.textContent = blurb;
          card.appendChild(desc);
        }
        grid.appendChild(card);
      }
    }
  }

  function renderTools(rows) {
    allTools = rows && rows.length ? rows : [];
    updateCounts(allTools);
    applyFilter(currentFilter, true);
  }

  function applyFilter(filter, keepPane) {
    currentFilter = filter || "all";
    var titles = {
      all: "No tools yet",
      favorites: "No favorites",
      cli: "No CLI tools",
      gui: "No GUI tools",
      appimages: "No AppImages",
      repos: "No repos",
      "needs-update": "No updates",
      untrusted: "Nothing untrusted"
    };
    var title = gd("emptyTitle");
    if (title && titles[currentFilter]) title.textContent = titles[currentFilter];
    if (!keepPane) setPane("grid");
    else setNavActive();
    var shown = [];
    var i;
    for (i = 0; i < allTools.length; i++) {
      var x = allTools[i];
      if (currentFilter === "favorites" && !x.favorite) continue;
      if (currentFilter === "cli" && x.launch_mode !== "terminal") continue;
      if (currentFilter === "gui" && x.launch_mode !== "gui") continue;
      if (currentFilter === "appimages" && x.kind !== "appimage") continue;
      if (currentFilter === "repos" && x.kind !== "repo") continue;
      if (currentFilter === "untrusted" && x.trusted) continue;
      if (currentFilter === "needs-update" && !(x.tags && x.tags.indexOf("needs-update") >= 0)) continue;
      shown.push(x);
    }
    paintTools(shown);
  }

  function findTool(id) {
    var i;
    for (i = 0; i < allTools.length; i++) {
      if (allTools[i].id === id) return allTools[i];
    }
    return null;
  }

  function closeDetail() {
    selectedId = null;
    pendingDiscover = null;
    var pane = gd("detail");
    if (pane && pane.classList) {
      pane.classList.remove("open");
      pane.classList.remove("hidden");
    }
    paintTools(shownTools);
    paintDiscover(discoverHits);
  }

  function showDetail(tool) {
    pendingDiscover = null;
    selectedId = tool.id;
    var pane = gd("detail");
    var body = gd("detailBody");
    if (!pane || !body) return;
    if (pane.classList) {
      pane.classList.remove("hidden");
      pane.classList.add("open");
    }
    body.innerHTML = "";
    var bar = document.createElement("div");
    bar.className = "detail-bar";
    var back = document.createElement("button");
    back.type = "button";
    back.className = "ghost";
    back.id = "dBack";
    back.textContent = "Return";
    var launch = document.createElement("button");
    launch.type = "button";
    launch.className = "primary";
    launch.id = "dLaunch";
    launch.innerHTML = canLaunch(tool)
      ? '<span class="ico" data-icon="play"></span>Launch'
      : '<span class="ico" data-icon="play"></span>Inspect';
    bar.appendChild(back);
    bar.appendChild(launch);
    var h = document.createElement("h2");
    h.textContent = tool.name || "tool";
    var path = document.createElement("div");
    path.className = "path";
    path.textContent = tool.path || "";
    var p = document.createElement("p");
    p.textContent = cleanDesc(tool.description) || "No description";
    body.appendChild(bar);
    body.appendChild(makeIconEl(tool, "64px"));
    body.appendChild(h);
    body.appendChild(path);
    body.appendChild(p);
    if (tool.caveat) {
      var caveat = document.createElement("p");
      caveat.className = "hint detail-caveat";
      caveat.textContent = String(tool.caveat);
      body.appendChild(caveat);
    }
    mountIcons(body);
    paintTools(shownTools);
  }

  function paintDiscover(rows) {
    var host = gd("discoverResults");
    if (!host) return;
    host.innerHTML = "";
    if (!rows || !rows.length) {
      var p = document.createElement("p");
      p.className = "hint discover-empty";
      p.textContent = "Search GitHub for public repositories. Results show repo logos and stars — not your local dock.";
      host.appendChild(p);
      return;
    }
    var i;
    for (i = 0; i < rows.length; i++) {
      (function (repo) {
        var card = document.createElement("article");
        var on = pendingDiscover && pendingDiscover.owner === repo.owner && pendingDiscover.repo === repo.repo;
        card.className = "card repo-hit" + (on ? " selected" : "");
        var name = document.createElement("div");
        name.className = "card-name";
        name.textContent = repo.repo || "";
        var sub = document.createElement("div");
        sub.className = "card-sub";
        sub.textContent = (repo.owner || "") + "/" + (repo.repo || "") + " · ★ " + (repo.stars || 0);
        var desc = document.createElement("div");
        desc.className = "card-desc";
        desc.textContent = cleanDesc(repo.description) || "No description";
        card.appendChild(makeIconEl({ name: repo.repo, github_owner: repo.owner, github_repo: repo.repo }));
        card.appendChild(name);
        card.appendChild(sub);
        card.appendChild(desc);
        card.setAttribute("data-discover", repo.owner + "/" + repo.repo);
        host.appendChild(card);
      })(rows[i]);
    }
  }

  function showDiscoverDetail(repo) {
    pendingDiscover = repo;
    selectedId = null;
    var pane = gd("detail");
    var body = gd("detailBody");
    if (!pane || !body) return;
    if (pane.classList) {
      pane.classList.remove("hidden");
      pane.classList.add("open");
    }
    body.innerHTML = "";
    var bar = document.createElement("div");
    bar.className = "detail-bar";
    var back = document.createElement("button");
    back.type = "button";
    back.className = "ghost";
    back.id = "dBack";
    back.textContent = "Return";
    var install = document.createElement("button");
    install.type = "button";
    install.className = "primary";
    install.id = "dInstall";
    install.textContent = "Install";
    bar.appendChild(back);
    bar.appendChild(install);
    var h = document.createElement("h2");
    h.textContent = repo.repo || "repo";
    var path = document.createElement("div");
    path.className = "path";
    path.textContent = (repo.owner || "") + "/" + (repo.repo || "");
    var stats = document.createElement("div");
    stats.className = "detail-stats";
    var star = document.createElement("span");
    star.className = "badge";
    star.textContent = "★ " + (repo.stars || 0);
    stats.appendChild(star);
    var p = document.createElement("p");
    p.className = "detail-lead";
    p.textContent = cleanDesc(repo.description) || "No description on GitHub yet.";
    body.appendChild(bar);
    body.appendChild(makeIconEl({ name: repo.repo, github_owner: repo.owner, github_repo: repo.repo }, "64px"));
    body.appendChild(h);
    body.appendChild(path);
    body.appendChild(stats);
    body.appendChild(p);
    paintDiscover(discoverHits);
  }

  function runDiscover() {
    var qEl = gd("discoverQ");
    var q = qEl && qEl.value ? qEl.value.replace(/^\s+|\s+$/g, "") : "";
    if (!q) {
      showError("Enter a search query");
      return;
    }
    var host = gd("discoverResults");
    if (host) host.innerHTML = "<p class=\"hint discover-empty\">Searching GitHub…</p>";
    invoke("discover_search", { q: q, category: discoverChip })
      .then(function (rows) {
        discoverHits = rows && rows.length ? rows : [];
        paintDiscover(discoverHits);
      })
      .catch(function (e) {
        if (host) host.innerHTML = "";
        showError(e && e.message ? e.message : e);
      });
  }

  function installDiscover(repo) {
    if (!repo) return;
    invoke("discover_assets", { owner: repo.owner, repo: repo.repo })
      .then(function (rel) {
        var assets = (rel && rel.assets) || [];
        var rec = null;
        var i;
        for (i = 0; i < assets.length; i++) {
          if (assets[i].recommended && !assets[i].is_checksum) {
            rec = assets[i];
            break;
          }
        }
        if (!rec) {
          for (i = 0; i < assets.length; i++) {
            if (!assets[i].is_checksum) {
              rec = assets[i];
              break;
            }
          }
        }
        if (rec) {
          return invoke("start_download", {
            url: rec.url,
            filename: rec.name,
            owner: repo.owner,
            repo: repo.repo,
            description: repo.description,
            extract: /\.(zip|tar\.gz|tgz|tar\.xz)$/i.test(rec.name)
          });
        }
        if (rel && rel.source_zip_url) {
          return invoke("start_download", {
            url: rel.source_zip_url,
            filename: repo.repo + "-src.zip",
            owner: repo.owner,
            repo: repo.repo,
            description: repo.description,
            extract: true
          });
        }
        throw new Error("No installable release for this repository");
      })
      .then(function () {
        setStatus("Download started", "done");
      })
      .catch(function (e) {
        showError(e && e.message ? e.message : e);
      });
  }

  function canLaunch(tool) {
    return !!(tool && tool.launch_command && String(tool.launch_command).replace(/^\s+|\s+$/g, ""));
  }

  function launchTool(tool, confirm) {
    if (!tool || !tool.id) return;
    invoke("launch_tool", { id: tool.id, confirm: !!confirm })
      .then(function () {
        if (canLaunch(tool)) setStatus("Launched " + (tool.name || "tool"), "done");
        else setStatus(tool.caveat || ("Opened " + (tool.name || "tool")), "done");
      })
      .catch(function (e) {
        var msg = String(e && e.message ? e.message : e);
        if (msg.indexOf("untrusted") >= 0) {
          pendingLaunch = tool;
          var modal = gd("modal");
          var cmd = gd("modalCmd");
          if (cmd) cmd.textContent = tool.launch_command || tool.path || "";
          if (modal && modal.classList) modal.classList.remove("hidden");
          return;
        }
        showError(msg);
      });
  }

  function fillSettings(cfg) {
    if (!cfg) return;
    function check(id, v) {
      var n = gd(id);
      if (n) n.checked = !!v;
    }
    function val(id, v) {
      var n = gd(id);
      if (n) n.value = v || "";
    }
    check("optUnknown", cfg.include_unknown_executables);
    check("optGithub", cfg.github_metadata);
    check("optOtherGit", cfg.include_other_git);
    check("optLocalApps", cfg.include_local_apps);
    check("optGithubOnly", cfg.github_only !== false);
    val("optRoots", cfg.scan_roots && cfg.scan_roots.join ? cfg.scan_roots.join("\n") : "");
    val("optDownloadDir", cfg.download_dir);
    val("optToken", cfg.github_token);
  }

  function readSettings(base) {
    var cfg = base || {};
    function checked(id) {
      var n = gd(id);
      return !!(n && n.checked);
    }
    cfg.include_unknown_executables = checked("optUnknown");
    cfg.github_metadata = checked("optGithub");
    cfg.include_other_git = checked("optOtherGit");
    cfg.include_local_apps = checked("optLocalApps");
    cfg.github_only = checked("optGithubOnly");
    var roots = gd("optRoots");
    cfg.scan_roots = roots
      ? roots.value.split("\n").map(function (s) { return s.replace(/^\s+|\s+$/g, ""); }).filter(Boolean)
      : cfg.scan_roots || [];
    var dl = gd("optDownloadDir");
    cfg.download_dir = dl && dl.value.replace(/^\s+|\s+$/g, "") ? dl.value.replace(/^\s+|\s+$/g, "") : null;
    var tok = gd("optToken");
    cfg.github_token = tok ? tok.value.replace(/^\s+|\s+$/g, "") : cfg.github_token || "";
    return cfg;
  }

  function rescan() {
    setStatus("Scanning…", "scanning");
    var t2 = gd("emptyTitle");
    if (t2) t2.textContent = "Scanning…";
    invoke("scan_now")
      .then(function () {
        return pollScan(0);
      })
      .catch(function (e) {
        setStatus("Scan failed", "error");
        showError(e && e.message ? e.message : e);
      });
  }

  function pollScan(n) {
    return invoke("get_status").then(function (s) {
      if (s && s.message) setStatus(s.message, s.status || "idle");
      if (s && s.status === "scanning" && n < 80) {
        return new Promise(function (resolve) {
          setTimeout(function () {
            resolve(pollScan(n + 1));
          }, 400);
        });
      }
      return invoke("list_tools", { filter: "all" }).then(function (rows) {
        renderTools(rows);
        var count = rows && rows.length ? rows.length : 0;
        setStatus(count ? "Found " + count + " tools" : (s && s.message) || "No tools found", "done");
      });
    });
  }

  function fallbackBoot() {
    if (window.__gdBound) return;
    invoke("get_config")
      .then(function (cfg) {
        if (cfg) configCache = cfg;
        configReady = true;
        fillSettings(configCache);
      })
      .catch(function () {});
    invoke("list_tools", { filter: "all" })
      .then(function (rows) {
        if (rows && rows.length) {
          renderTools(rows);
          return;
        }
        rescan();
      })
      .catch(function (e) {
        showError(e && e.message ? e.message : e);
      });
  }

  document.addEventListener("click", function (ev) {
    if (window.__gdBound) return;
    var launchBtn = ev.target.closest ? ev.target.closest("[data-launch]") : null;
    if (launchBtn) {
      ev.preventDefault();
      ev.stopPropagation();
      var lt = findTool(launchBtn.getAttribute("data-launch"));
      if (lt) launchTool(lt, false);
      return;
    }
    var card = ev.target.closest ? ev.target.closest("[data-tool-id]") : null;
    if (card && gd("grid") && gd("grid").contains(card)) {
      var tool = findTool(card.getAttribute("data-tool-id"));
      if (tool) showDetail(tool);
      return;
    }
    var dcard = ev.target.closest ? ev.target.closest("[data-discover]") : null;
    if (dcard) {
      var key = dcard.getAttribute("data-discover") || "";
      var parts = key.split("/");
      var hit = null;
      var di;
      for (di = 0; di < discoverHits.length; di++) {
        if (discoverHits[di].owner === parts[0] && discoverHits[di].repo === parts[1]) hit = discoverHits[di];
      }
      if (hit) showDiscoverDetail(hit);
      return;
    }
    var btn = ev.target.closest ? ev.target.closest("button, a") : null;
    if (!btn) return;
    var id = btn.id || "";
    var nav = btn.getAttribute("data-nav");
    var filter = btn.getAttribute("data-filter");
    if (id === "settingsBtn" || id === "settingsNav" || id === "emptyConfigure" || nav === "settings") {
      if (ev.preventDefault) ev.preventDefault();
      setPane("settings");
      fillSettings(configCache);
      return;
    }
    if (id === "discoverNav" || nav === "discover") {
      if (ev.preventDefault) ev.preventDefault();
      setPane("discover");
      paintDiscover(discoverHits);
      return;
    }
    if (id === "settingsClose" || id === "closeDetail" || id === "dBack") {
      if (ev.preventDefault) ev.preventDefault();
      if (id === "dBack" || id === "closeDetail") closeDetail();
      else setPane("grid");
      return;
    }
    if (id === "dLaunch") {
      var sel = findTool(selectedId);
      if (sel) launchTool(sel, false);
      return;
    }
    if (id === "dInstall") {
      if (pendingDiscover) installDiscover(pendingDiscover);
      return;
    }
    if (id === "viewGrid") {
      viewMode = "grid";
      paintTools(shownTools);
      return;
    }
    if (id === "viewList") {
      viewMode = "list";
      paintTools(shownTools);
      return;
    }
    if (id === "settingsSave") {
      if (!configReady) {
        showError("Settings are still loading");
        return;
      }
      configCache = readSettings(configCache);
      invoke("save_config", { config: configCache })
        .then(function () {
          setPane("grid");
          rescan();
        })
        .catch(function (e) {
          showError(e && e.message ? e.message : e);
        });
      return;
    }
    if (id === "themeBtn") {
      var cur = document.documentElement.getAttribute("data-theme") === "dark" ? "dark" : "light";
      var next = cur === "dark" ? "light" : "dark";
      document.documentElement.setAttribute("data-theme", next);
      try {
        localStorage.setItem("gitdock.theme", next);
      } catch (e2) {}
      return;
    }
    if (id === "localToolsBtn") {
      if (!configReady) {
        showError("Settings are still loading");
        return;
      }
      configCache.github_only = configCache.github_only === false;
      invoke("save_config", { config: configCache })
        .then(function () {
          rescan();
        })
        .catch(function (e) {
          showError(e && e.message ? e.message : e);
        });
      return;
    }
    if (id === "modalOk") {
      setHidden("modal", true);
      if (pendingLaunch) launchTool(pendingLaunch, true);
      pendingLaunch = null;
      return;
    }
    if (id === "modalCancel") {
      setHidden("modal", true);
      pendingLaunch = null;
      return;
    }
    if (filter) {
      applyFilter(filter);
      return;
    }
    if (id === "rescan" || id === "emptyRescan") {
      rescan();
    }
  });

  function onReady(fn) {
    if (document.readyState === "complete" || document.readyState === "interactive") {
      setTimeout(fn, 0);
    } else {
      document.addEventListener("DOMContentLoaded", fn);
    }
  }

  onReady(function () {
    mountIcons();
    var form = gd("discoverForm");
    if (form) {
      form.addEventListener("submit", function (ev) {
        if (ev.preventDefault) ev.preventDefault();
        if (window.__gdBound) return;
        runDiscover();
      });
    }
    var chips = gd("discoverChips");
    if (chips) {
      chips.addEventListener("click", function (ev) {
        if (window.__gdBound) return;
        var b = ev.target.closest ? ev.target.closest("button[data-chip]") : null;
        if (!b) return;
        discoverChip = b.getAttribute("data-chip") || "all";
        var all = chips.querySelectorAll("button");
        var i;
        for (i = 0; i < all.length; i++) {
          if (all[i].classList) {
            if (all[i] === b) all[i].classList.add("active");
            else all[i].classList.remove("active");
          }
        }
      });
    }
    setTimeout(function () {
      if (!window.__gdBound) fallbackBoot();
    }, 0);
  });
})();

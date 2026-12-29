/* GitDock boot — ES5. Hides the script-warning, applies theme, and
   drives Settings / Discover / Rescan if app.js never binds. */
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

  function gd(id) {
    return document.getElementById(id);
  }

  function hasClass(n, name) {
    return n && (" " + n.className + " ").indexOf(" " + name + " ") >= 0;
  }

  function setHidden(id, yes) {
    var n = gd(id);
    if (!n) return;
    if (n.classList) {
      if (yes) n.classList.add("hidden");
      else n.classList.remove("hidden");
      return;
    }
    if (yes && !hasClass(n, "hidden")) n.className = n.className + " hidden";
    if (!yes && hasClass(n, "hidden")) {
      n.className = n.className.replace(/\bhidden\b/g, "").replace(/\s+/g, " ");
    }
  }

  function mountIcons() {
    var nodes = document.querySelectorAll(".ico[data-icon]");
    var i;
    for (i = 0; i < nodes.length; i++) {
      var name = nodes[i].getAttribute("data-icon");
      if (ICONS[name]) nodes[i].innerHTML = ICONS[name];
    }
  }

  function setPane(name) {
    setHidden("discover", name !== "discover");
    setHidden("settingsView", name !== "settings");
    if (name === "grid") {
      var grid = gd("grid");
      var has = grid && grid.children && grid.children.length;
      setHidden("grid", !has);
      setHidden("empty", !!has);
    } else {
      setHidden("grid", true);
      setHidden("empty", true);
    }
    var nav = gd("nav");
    if (nav) {
      var buttons = nav.querySelectorAll("[data-nav], [data-filter]");
      var j;
      for (j = 0; j < buttons.length; j++) {
        var b = buttons[j];
        var navName = b.getAttribute("data-nav");
        var on = navName ? navName === name : name === "grid";
        if (b.classList) {
          if (on && navName) b.classList.add("active");
          else if (navName) b.classList.remove("active");
        }
      }
    }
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
        var e = new Error((data && data.error) || res.statusText || "request failed");
        throw e;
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

  var allTools = [];

  function paintTools(rows) {
    var grid = gd("grid");
    if (!grid) return;
    grid.innerHTML = "";
    if (!rows || !rows.length) {
      setHidden("grid", true);
      setHidden("empty", false);
      return;
    }
    setHidden("empty", true);
    setHidden("grid", false);
    var i;
    for (i = 0; i < rows.length; i++) {
      var tool = rows[i];
      var card = document.createElement("article");
      card.className = "card";
      var name = document.createElement("div");
      name.className = "card-name";
      name.textContent = tool.name || tool.path || "tool";
      var desc = document.createElement("div");
      desc.className = "card-desc";
      desc.textContent = tool.description || tool.path || "";
      card.appendChild(name);
      card.appendChild(desc);
      grid.appendChild(card);
    }
  }

  function renderTools(rows) {
    allTools = rows && rows.length ? rows : [];
    paintTools(allTools);
  }

  function applyFilter(filter) {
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
    if (title && titles[filter]) title.textContent = titles[filter];
    setPane("grid");
    if (!allTools.length) return;
    var shown = [];
    var i;
    for (i = 0; i < allTools.length; i++) {
      var t = allTools[i];
      if (filter === "favorites" && !t.favorite) continue;
      if (filter === "cli" && t.launch_mode !== "terminal") continue;
      if (filter === "gui" && t.launch_mode !== "gui") continue;
      if (filter === "appimages" && t.kind !== "appimage") continue;
      if (filter === "repos" && t.kind !== "repo") continue;
      if (filter === "untrusted" && t.trusted) continue;
      if (filter === "needs-update" && !(t.tags && t.tags.indexOf("needs-update") >= 0)) continue;
      shown.push(t);
    }
    if (!shown.length) {
      paintTools([]);
      if (title && titles[filter]) title.textContent = titles[filter];
      return;
    }
    paintTools(shown);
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
    val(
      "optRoots",
      (cfg.scan_roots && cfg.scan_roots.join) ? cfg.scan_roots.join("\n") : ""
    );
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

  var configCache = { github_only: true };
  var configReady = false;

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
    var btn = ev.target.closest ? ev.target.closest("button, a") : null;
    if (!btn) return;
    var id = btn.id || "";
    var nav = btn.getAttribute("data-nav");
    var filter = btn.getAttribute("data-filter");
    if (id === "settingsBtn" || id === "settingsNav" || id === "emptyConfigure" || nav === "settings") {
      setPane("settings");
      fillSettings(configCache);
      return;
    }
    if (id === "discoverNav" || nav === "discover") {
      setPane("discover");
      return;
    }
    if (id === "settingsClose") {
      if (ev.preventDefault) ev.preventDefault();
      setPane("grid");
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
    setTimeout(function () {
      if (!window.__gdBound) fallbackBoot();
    }, 0);
  });
})();

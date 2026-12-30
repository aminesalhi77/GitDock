export function cleanDesc(s: string | null | undefined, max = 180): string {
  let x = String(s || "");
  x = x.replace(/<<<<<<<[^\n]*\n?/g, "").replace(/^=======\s*$/gm, "").replace(/>>>>>>>[^\n]*\n?/g, "");
  x = x.replace(/<[^>]+>/g, " ");
  x = x.replace(/!\[[^\]]*\]\s*\([^)]*\)/g, " ");
  x = x.replace(/\[([^\]]*)\]\s*\([^)]*\)/g, "$1");
  x = x.replace(/\[![^\]]*/g, "");
  x = x.replace(/https?:\/\/\S+/g, " ");
  x = x.replace(/\[\]|\(\)/g, " ");
  x = x.replace(/\]\s*\(/g, " ");
  x = x.replace(/[#*_>`]+/g, " ");
  x = x.replace(/\s+/g, " ").trim();
  if (!x || /^[[\]()|.\-–—\s]*$/.test(x)) return "";
  if (x.includes("](") || x.includes("[]")) return "";
  if (x.length > max) {
    const slice = x.slice(0, max - 1);
    const sp = slice.lastIndexOf(" ");
    x = `${(sp > max / 3 ? slice.slice(0, sp) : slice).trim()}…`;
  }
  return x;
}

export function initials(name: string): string {
  const parts = String(name || "?").trim().split(/[\s._-]+/).filter(Boolean);
  const a = (parts[0] || "?").slice(0, 1);
  const b = (parts[1] || parts[0] || "").slice(1, 2) || (parts[0] || "").slice(1, 2);
  return (a + b).toUpperCase();
}

export function canLaunch(tool: { launch_command?: string } | null | undefined): boolean {
  return !!(tool && tool.launch_command && String(tool.launch_command).trim());
}

export function planStatus(tool: { plan_status?: string | null; launch_command?: string; intent?: string } | null | undefined): "ready" | "missing-runtime" | "inspect" {
  const s = String(tool?.plan_status || "").toLowerCase();
  if (s === "ready" || s === "missing-runtime" || s === "inspect") return s;
  if (!canLaunch(tool)) return "inspect";
  return "ready";
}

export function statusLabel(status: string): string {
  if (status === "ready") return "Ready";
  if (status === "missing-runtime") return "Missing runtime";
  return "Inspect";
}

export function hostOs(): "linux" | "macos" | "windows" {
  const ua = typeof navigator === "undefined" ? "" : navigator.userAgent;
  if (/windows/i.test(ua)) return "windows";
  if (/mac os|macintosh/i.test(ua)) return "macos";
  return "linux";
}

export function runtimeInstallCommand(need: string, os = hostOs()): string {
  const raw = String(need || "").toLowerCase();
  const key = raw.includes("godot")
    ? "godot"
    : raw.includes("node") || raw.includes("npm")
      ? "node"
      : raw.includes("go")
        ? "go"
        : raw.includes("python") || raw.includes("pip")
          ? "python"
          : raw.includes("rust") || raw.includes("cargo")
            ? "rust"
            : raw;
  const table: Record<string, Record<string, string>> = {
    go: {
      linux: "sudo apt install golang-go",
      macos: "brew install go",
      windows: "winget install GoLang.Go",
    },
    node: {
      linux: "sudo apt install nodejs npm",
      macos: "brew install node",
      windows: "winget install OpenJS.NodeJS",
    },
    python: {
      linux: "sudo apt install python3 python3-pip python3-venv",
      macos: "brew install python",
      windows: "winget install Python.Python.3.12",
    },
    rust: {
      linux: "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh",
      macos: "brew install rustup && rustup default stable",
      windows: "winget install Rustlang.Rustup",
    },
    godot: {
      linux: "sudo apt install godot4 || flatpak install flathub org.godotengine.Godot",
      macos: "brew install --cask godot",
      windows: "winget install GodotEngine.GodotEngine",
    },
  };
  return table[key]?.[os] || "";
}

export function compactNumber(n: number): string {
  const v = Math.max(0, Number(n) || 0);
  if (v >= 1_000_000) return `${(v / 1_000_000).toFixed(1).replace(/\.0$/, "")}M`;
  if (v >= 1000) return `${(v / 1000).toFixed(1).replace(/\.0$/, "")}k`;
  return String(Math.round(v));
}

export function formatBytes(n: number): string {
  const v = Math.max(0, Number(n) || 0);
  if (v < 1024) return `${Math.round(v)} B`;
  if (v < 1024 * 1024) return `${(v / 1024).toFixed(1)} KB`;
  return `${(v / (1024 * 1024)).toFixed(1)} MB`;
}

export function downloadPercent(bytes: number, total: number): number | null {
  if (!total || total <= 0) return null;
  return Math.max(0, Math.min(100, Math.round((bytes / total) * 100)));
}

export function isMetadataAssetName(name: string): boolean {
  const n = String(name || "").toLowerCase();
  return (
    n.endsWith(".json") ||
    n.endsWith(".txt") ||
    n.endsWith(".md") ||
    n.endsWith(".markdown") ||
    n.endsWith(".yml") ||
    n.endsWith(".yaml") ||
    n.endsWith(".xml") ||
    n.endsWith(".toml") ||
    n.endsWith(".csv") ||
    n.endsWith(".html") ||
    n.endsWith(".svg") ||
    n.endsWith(".png") ||
    n.endsWith(".jpg") ||
    n.endsWith(".jpeg") ||
    n.endsWith(".pdf") ||
    n.endsWith(".asc") ||
    n.endsWith(".sig") ||
    n.includes("sbom") ||
    n.includes("attestation") ||
    n.includes("provenance")
  );
}

export function isArchiveAssetName(name: string): boolean {
  const n = String(name || "").toLowerCase();
  return n.endsWith(".tar.gz") || n.endsWith(".tgz") || n.endsWith(".tar.xz") || n.endsWith(".zip");
}

export function pickDiscoverAsset<T extends { name?: string; recommended?: boolean; is_checksum?: boolean; score?: number }>(
  assets: T[] | null | undefined,
): T | undefined {
  const rows = (assets || []).filter((a) => !a.is_checksum && !isMetadataAssetName(String(a.name || "")));
  const recommended = rows.find((a) => a.recommended);
  if (recommended) return recommended;
  let best: T | undefined;
  let bestScore = 0;
  for (const a of rows) {
    const s = a.score || 0;
    if (s > bestScore) {
      bestScore = s;
      best = a;
    }
  }
  return bestScore > 0 ? best : undefined;
}

export function actionPreview(tool: { launch_command?: string; caveat?: string | null; intent?: string } | null | undefined): string {
  const cmd = String(tool?.launch_command || "").trim();
  if (cmd) return cmd;
  if (tool?.caveat) return tool.caveat;
  if (tool?.intent === "docs-only") return "Docs only";
  return "Inspect";
}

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

export function actionPreview(tool: { launch_command?: string; caveat?: string | null; intent?: string } | null | undefined): string {
  const cmd = String(tool?.launch_command || "").trim();
  if (cmd) return cmd;
  if (tool?.caveat) return tool.caveat;
  if (tool?.intent === "docs-only") return "Docs only";
  return "Inspect";
}

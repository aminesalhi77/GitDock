export function cleanDesc(s: string | null | undefined, max = 180): string {
  let x = String(s || "");
  x = x.replace(/<<<<<<<[^\n]*\n?/g, "").replace(/^=======\s*$/gm, "").replace(/>>>>>>>[^\n]*\n?/g, "");
  x = x.replace(/<[^>]+>/g, " ");
  x = x.replace(/!\[[^\]]*\]\([^)]*\)/g, "");
  x = x.replace(/\[([^\]]+)\]\([^)]*\)/g, "$1");
  x = x.replace(/\[![^\]]*/g, "");
  x = x.replace(/https?:\/\/\S+/g, "");
  x = x.replace(/[#*_>`]+/g, " ");
  x = x.replace(/\s+/g, " ").trim();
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

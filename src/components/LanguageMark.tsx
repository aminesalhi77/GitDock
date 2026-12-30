/** Line glyphs when a tool has no local logo. Never letters. */
export function glyphKind(raw?: string | null): "rust" | "python" | "node" | "go" | "godot" | "shell" | "appimage" | "git" {
  const k = String(raw || "").toLowerCase();
  if (k.includes("rust")) return "rust";
  if (k.includes("python")) return "python";
  if (k.includes("javascript") || k.includes("typescript") || k === "js" || k === "ts" || k.includes("node")) return "node";
  if (k === "go" || k.includes("golang")) return "go";
  if (k.includes("godot")) return "godot";
  if (k.includes("shell") || k.includes("bash") || k.includes("zsh") || k === "cli") return "shell";
  if (k.includes("appimage")) return "appimage";
  return "git";
}

export function LanguageMark({ kind, title }: { kind?: string | null; title?: string }) {
  const k = glyphKind(kind);
  return (
    <svg viewBox="0 0 32 32" className="lang-mark" aria-hidden={!title} role={title ? "img" : undefined}>
      {title ? <title>{title}</title> : null}
      {k === "rust" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round">
          <circle cx="16" cy="16" r="7" />
          <path d="M10 14h12M12 19c2 2 6 2 8 0" />
          <path d="M8 11l3 2M24 11l-3 2M8 21l3-1M24 21l-3-1M16 7v3M16 22v3" />
        </g>
      ) : null}
      {k === "python" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
          <path d="M19 8c0-2-2-3-5-3H11c-3 0-5 2-5 5v3h8c2 0 3 1 3 3" />
          <path d="M13 24c0 2 2 3 5 3h3c3 0 5-2 5-5v-3h-8c-2 0-3-1-3-3" />
          <circle cx="13" cy="10" r="1" fill="currentColor" stroke="none" />
          <circle cx="19" cy="22" r="1" fill="currentColor" stroke="none" />
        </g>
      ) : null}
      {k === "node" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round">
          <path d="M16 4l10 6v12l-10 6L6 22V10z" />
          <path d="M16 16v12M16 16L6 10M16 16l10-6" />
        </g>
      ) : null}
      {k === "go" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
          <ellipse cx="16" cy="17" rx="9" ry="7" />
          <circle cx="13" cy="16" r="1.2" fill="currentColor" stroke="none" />
          <circle cx="19" cy="16" r="1.2" fill="currentColor" stroke="none" />
          <path d="M8 14c2-4 14-4 16 0M12 24v2M20 24v2" />
        </g>
      ) : null}
      {k === "godot" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8">
          <rect x="8" y="10" width="16" height="14" rx="3" />
          <circle cx="13" cy="17" r="1.4" fill="currentColor" stroke="none" />
          <circle cx="19" cy="17" r="1.4" fill="currentColor" stroke="none" />
          <path d="M12 8h8M16 8v2" />
        </g>
      ) : null}
      {k === "shell" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
          <rect x="5" y="7" width="22" height="18" rx="3" />
          <path d="M10 13l4 3-4 3M16 19h6" />
        </g>
      ) : null}
      {k === "appimage" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round">
          <rect x="9" y="6" width="14" height="20" rx="3" />
          <path d="M9 12h14M16 16v6" />
        </g>
      ) : null}
      {k === "git" ? (
        <g fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
          <circle cx="10" cy="24" r="3" />
          <circle cx="10" cy="8" r="3" />
          <circle cx="22" cy="16" r="3" />
          <path d="M10 11v10M10 8c0 5 5 8 9 8" />
        </g>
      ) : null}
    </svg>
  );
}

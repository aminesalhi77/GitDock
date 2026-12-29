import { useEffect, useState } from "react";
import { initials } from "@/lib/text";
import { ipc } from "@/lib/ipc";
import type { Tool } from "@/lib/types";

export function ToolIcon({ tool, size }: { tool: Pick<Tool, "id" | "name" | "icon_path">; size?: string }) {
  const [src, setSrc] = useState<string | null>(null);
  const [loading, setLoading] = useState(!!(tool.icon_path && tool.id));

  useEffect(() => {
    let alive = true;
    if (!(tool.icon_path && tool.id)) {
      setSrc(null);
      setLoading(false);
      return;
    }
    setLoading(true);
    setSrc(null);
    const timer = window.setTimeout(() => {
      if (alive) setLoading(false);
    }, 4000);
    ipc
      .toolIcon(tool.id)
      .then((u) => {
        if (!alive || !u) {
          setLoading(false);
          return;
        }
        const img = new Image();
        img.onload = () => {
          if (!alive) return;
          window.clearTimeout(timer);
          setSrc(u);
          setLoading(false);
        };
        img.onerror = () => {
          if (!alive) return;
          window.clearTimeout(timer);
          setLoading(false);
        };
        img.src = u;
      })
      .catch(() => {
        if (alive) setLoading(false);
      });
    return () => {
      alive = false;
      window.clearTimeout(timer);
    };
  }, [tool.id, tool.icon_path]);

  return (
    <div
      className={`card-icon fallback ${loading ? "is-icon-loading" : ""}`}
      style={size ? { width: size, height: size } : undefined}
    >
      {src ? (
        <img src={src} alt="" style={{ opacity: 1 }} />
      ) : (
        <span className="text-base font-bold text-[var(--accent)]">{initials(tool.name)}</span>
      )}
    </div>
  );
}

import { useEffect, useState } from "react";
import { LanguageMark } from "@/components/LanguageMark";
import { ipc } from "@/lib/ipc";
import type { Tool } from "@/lib/types";

function needsLightWell(img: HTMLImageElement): boolean {
  try {
    const c = document.createElement("canvas");
    c.width = 16;
    c.height = 16;
    const ctx = c.getContext("2d", { willReadFrequently: true });
    if (!ctx) return darkTheme();
    ctx.clearRect(0, 0, 16, 16);
    ctx.drawImage(img, 0, 0, 16, 16);
    const data = ctx.getImageData(0, 0, 16, 16).data;
    let lum = 0;
    let n = 0;
    let trans = 0;
    for (let i = 0; i < data.length; i += 4) {
      const a = data[i + 3];
      if (a < 24) {
        trans += 1;
        continue;
      }
      lum += (0.2126 * data[i] + 0.7152 * data[i + 1] + 0.0722 * data[i + 2]) * (a / 255);
      n += 1;
    }
    const avg = n ? lum / n : 0;
    const transRatio = trans / (data.length / 4);
    return transRatio > 0.18 || avg < 90;
  } catch {
    return darkTheme();
  }
}

function darkTheme(): boolean {
  return document.documentElement.getAttribute("data-theme") === "dark";
}

export function ToolIcon({
  tool,
  size,
  kind,
}: {
  tool: Pick<Tool, "id" | "name" | "icon_path"> & { runtime?: string | null };
  size?: string;
  kind?: string | null;
}) {
  const [src, setSrc] = useState<string | null>(null);
  const [loading, setLoading] = useState(!!(tool.icon_path && tool.id));
  const [well, setWell] = useState(false);
  const mark = kind || tool.runtime || tool.name;

  useEffect(() => {
    let alive = true;
    if (!(tool.icon_path && tool.id)) {
      setSrc(null);
      setLoading(false);
      setWell(false);
      return;
    }
    setLoading(true);
    setSrc(null);
    setWell(false);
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
          setWell(needsLightWell(img));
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
      className={`card-icon fallback ${loading ? "is-icon-loading" : ""} ${src ? "has-logo" : ""} ${well ? "has-well" : ""}`}
      style={size ? { width: size, height: size } : undefined}
      title={src ? undefined : String(kind || tool.runtime || "")}
    >
      {src ? <img src={src} alt="" style={{ opacity: 1 }} /> : <LanguageMark kind={mark} title={tool.name} />}
    </div>
  );
}

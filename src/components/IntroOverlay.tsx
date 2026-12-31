import { useEffect, useRef, useState, type CSSProperties } from "react";
import { ipc } from "@/lib/ipc";
import { startIntroSound } from "@/lib/introSound";
import {
  FINAL_START_MS,
  INTRO_MS,
  LAYER_KEYS,
  MARK_UNITS,
  finalProgress,
  poseAt,
} from "@/lib/introTimeline";
import dockUrl from "@/assets/intro/dock.svg";
import hangingUrl from "@/assets/intro/hanging.svg";
import catUrl from "@/assets/intro/cat.svg";
import carryUrl from "@/assets/intro/carry.svg";
import hullUrl from "@/assets/intro/hull.svg";
import stackLowUrl from "@/assets/intro/stacklow.svg";
import stackTopUrl from "@/assets/intro/stacktop.svg";
import fullMarkUrl from "@/assets/gitdock-logo.png";

/** Settings > Appearance > "Preview intro" dispatches this to play the intro again. */
export const REPLAY_INTRO_EVENT = "gitdock:replay-intro";

/** True when the OS asks for reduced motion. The intro is then skipped entirely. */
export function prefersReducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function"
    && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

// Tile colour sampled from media/gitdock-logo.png.
const TILE = "#C85422";
// Sidebar logo box, used only if the sidebar cannot be measured.
const FALLBACK_TARGET = { left: 16, top: 16, width: 48, height: 48 };
const SHRINK_SHADOW = "0 1px 2px 0 rgb(0 0 0 / 0.05)";

type Rect = { left: number; top: number; width: number; height: number };
type AnimKey = "dock" | "hanging" | "cat" | "carry" | "ship" | "stacktop";

function startRect(): Rect {
  const size = Math.min(window.innerHeight * 0.6, 560);
  return {
    left: (window.innerWidth - size) / 2,
    top: (window.innerHeight - size) / 2,
    width: size,
    height: size,
  };
}

function sidebarRect(): Rect {
  const el = document.querySelector<HTMLImageElement>('img[alt="GitDock"]');
  if (el) {
    const r = el.getBoundingClientRect();
    if (r.width > 0) return { left: r.left, top: r.top, width: r.width, height: r.height };
  }
  return FALLBACK_TARGET;
}

const pct = (units: number) => (units / MARK_UNITS) * 100;
const px = (v: number) => `${v}px`;

/**
 * Startup animation (about 9 s). Plays on every launch unless Settings > "Skip startup
 * animation" is checked. Pointer-events are off, so the app keeps scanning and stays
 * clickable underneath. The last frame is the sidebar's own mark image.
 */
export function IntroOverlay() {
  // null = still reading the setting, false = done or skipped, true = playing.
  const [playing, setPlaying] = useState<boolean | null>(null);
  const [session, setSession] = useState(0);
  const refs = useRef<Partial<Record<AnimKey, HTMLElement | null>>>({});
  const markRef = useRef<HTMLDivElement | null>(null);
  const backdropRef = useRef<HTMLDivElement | null>(null);
  const fullRef = useRef<HTMLImageElement | null>(null);

  useEffect(() => {
    let cancelled = false;
    const reduce = prefersReducedMotion();
    ipc
      .getConfig()
      .then((cfg) => {
        if (!cancelled) setPlaying(!reduce && !cfg.skip_intro);
      })
      .catch(() => {
        // If the setting cannot be read, play the intro rather than hide it (unless reduced motion).
        if (!cancelled) setPlaying(!reduce);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    const replay = () => {
      if (prefersReducedMotion()) return;
      setPlaying(true);
      setSession((s) => s + 1);
    };
    window.addEventListener(REPLAY_INTRO_EVENT, replay);
    return () => window.removeEventListener(REPLAY_INTRO_EVENT, replay);
  }, []);

  useEffect(() => {
    if (!playing) return;
    const from = startRect();
    const start = performance.now();
    let raf = 0;

    const paint = (t: number) => {
      for (const key of Object.keys(LAYER_KEYS) as AnimKey[]) {
        const el = refs.current[key];
        if (!el) continue;
        const p = poseAt(LAYER_KEYS[key], t);
        el.style.opacity = String(p.o);
        el.style.transform = `translate(${pct(p.x)}%, ${pct(p.y)}%) rotate(${p.r}deg)`;
      }
      const mark = markRef.current;
      if (mark) {
        const e = finalProgress(t);
        // Measure the sidebar only while shrinking into it.
        const to = e > 0 ? sidebarRect() : from;
        const lerp = (a: number, b: number) => a + (b - a) * e;
        mark.style.left = px(lerp(from.left, to.left));
        mark.style.top = px(lerp(from.top, to.top));
        mark.style.width = px(lerp(from.width, to.width));
        mark.style.height = px(lerp(from.height, to.height));
        mark.style.boxShadow = e > 0 ? SHRINK_SHADOW : "none";
      }
      if (backdropRef.current) backdropRef.current.style.opacity = String(1 - finalProgress(t));
      if (fullRef.current) {
        fullRef.current.style.opacity = String(Math.min(1, Math.max(0, (t - (FINAL_START_MS + 100)) / 500)));
      }
    };

    const frame = (now: number) => {
      const t = now - start;
      paint(Math.min(t, INTRO_MS));
      if (t >= INTRO_MS) {
        setPlaying(false);
        return;
      }
      raf = requestAnimationFrame(frame);
    };

    paint(0);
    raf = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(raf);
  }, [playing, session]);

  // The sound starts with the picture, on the same timeline. Silent if audio is blocked.
  useEffect(() => {
    if (!playing) return;
    const sound = startIntroSound();
    return () => sound?.stop();
  }, [playing, session]);

  if (!playing) return null;

  const layer = (key: AnimKey, src: string, extra?: CSSProperties) => (
    <img
      ref={(el) => {
        refs.current[key] = el;
      }}
      src={src}
      alt=""
      draggable={false}
      className="absolute inset-0 h-full w-full select-none"
      style={{ opacity: 0, transformOrigin: "50% 50%", ...extra }}
    />
  );

  return (
    <div className="pointer-events-none fixed inset-0 z-[9999]" aria-hidden="true">
      <div ref={backdropRef} className="absolute inset-0 bg-[var(--bg)]" />
      <div
        ref={markRef}
        className="absolute overflow-hidden rounded-[22%]"
        style={{ background: TILE, boxShadow: "none" }}
      >
        {layer("dock", dockUrl, { opacity: 0 })}
        {layer("hanging", hangingUrl, { transformOrigin: "33.7% 33.7%" })}
        {layer("cat", catUrl)}
        {layer("carry", carryUrl)}
        <div
          ref={(el) => {
            refs.current.ship = el;
          }}
          className="absolute inset-0"
          style={{ transformOrigin: "74% 70%" }}
        >
          <img src={hullUrl} alt="" draggable={false} className="absolute inset-0 h-full w-full" />
          <img src={stackLowUrl} alt="" draggable={false} className="absolute inset-0 h-full w-full" />
          {layer("stacktop", stackTopUrl)}
        </div>
        <img
          ref={fullRef}
          src={fullMarkUrl}
          alt=""
          draggable={false}
          className="absolute inset-0 h-full w-full"
          style={{ opacity: 0 }}
        />
      </div>
    </div>
  );
}

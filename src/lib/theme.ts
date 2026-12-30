const THEME_KEY = "gitdock.theme";
const ACCENT_KEY = "gitdock.accent";
const SKIN_KEY = "gitdock.skin";
const VIEW_KEY = "gitdock.view";

export function readTheme(): string {
  try {
    return localStorage.getItem(THEME_KEY) || "system";
  } catch {
    return "system";
  }
}

export function readAccent(): string {
  try {
    return localStorage.getItem(ACCENT_KEY) || "terracotta";
  } catch {
    return "terracotta";
  }
}

export function readSkin(): string {
  try {
    return localStorage.getItem(SKIN_KEY) || "paper";
  } catch {
    return "paper";
  }
}

export function readView(): "grid" | "list" {
  try {
    return localStorage.getItem(VIEW_KEY) === "list" ? "list" : "grid";
  } catch {
    return "grid";
  }
}

export function applyTheme(theme: string) {
  const dark =
    theme === "dark" ||
    ((theme === "system" || !theme) && window.matchMedia("(prefers-color-scheme: dark)").matches);
  document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
  document.documentElement.classList.toggle("dark", dark);
  try {
    localStorage.setItem(THEME_KEY, theme);
  } catch {
    /* ignore */
  }
}

export function applyAccent(accent: string) {
  document.documentElement.setAttribute("data-accent", accent || "terracotta");
  try {
    localStorage.setItem(ACCENT_KEY, accent || "terracotta");
  } catch {
    /* ignore */
  }
}

export function applySkin(skin: string) {
  const s = skin || "paper";
  document.documentElement.setAttribute("data-skin", s);
  try {
    localStorage.setItem(SKIN_KEY, s);
  } catch {
    /* ignore */
  }
}

export function persistView(view: "grid" | "list") {
  try {
    localStorage.setItem(VIEW_KEY, view);
  } catch {
    /* ignore */
  }
}

export function cycleTheme(current: string): string {
  if (current === "light") return "dark";
  if (current === "dark") return "system";
  return "light";
}

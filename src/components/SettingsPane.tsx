import type { AppConfig } from "@/lib/types";
import { ACCENTS, SKINS } from "@/lib/types";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";
import { REPLAY_INTRO_EVENT, prefersReducedMotion } from "@/components/IntroOverlay";

export type SettingsPaneProps = {
  config: AppConfig;
  setConfig: (next: AppConfig | ((prev: AppConfig) => AppConfig)) => void;
  skin: string;
  setSkin: (skin: string) => void;
  setTheme: (theme: string) => void;
  accent: string;
  setAccent: (accent: string) => void;
  onBack: () => void;
  onSave: () => void;
};

/** Settings pane body (the content of the Settings view). Behaviour is unchanged from App.tsx. */
export function SettingsPane({ config, setConfig, skin, setSkin, setTheme, accent, setAccent, onBack, onSave }: SettingsPaneProps) {
  return (
    <div key="settings" className="pane-in mx-auto max-w-[640px] p-2">
      <h2 className="text-2xl font-semibold">Settings</h2>
      <p className="mb-4 text-sm text-[var(--muted)]">Scan, GitHub, and appearance. Nothing is uploaded. Scanning never executes files.</p>
      <section className="rise-in mb-3 rounded-gd border border-[var(--border)] bg-[var(--card)] p-4" style={{ ["--stagger" as string]: 0 }}>
        <h4 className="mb-2 text-sm font-semibold">Scan</h4>
        <label className="block text-sm">
          Scan roots (one path per line)
          <Textarea rows={5} value={(config.scan_roots || []).join("\n")} onChange={(e) => setConfig({ ...config, scan_roots: e.target.value.split("\n").map((s) => s.trim()).filter(Boolean) })} />
        </label>
        <label className="mt-3 flex gap-2 text-sm"><input type="checkbox" checked={config.github_only} onChange={(e) => setConfig({ ...config, github_only: e.target.checked })} /> GitHub repos only</label>
        <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.include_other_git} onChange={(e) => setConfig({ ...config, include_other_git: e.target.checked })} /> Also index git with no GitHub remote</label>
        <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.include_local_apps} onChange={(e) => setConfig({ ...config, include_local_apps: e.target.checked })} /> Also index AppImages and desktop entries</label>
        <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.include_unknown_executables} onChange={(e) => setConfig({ ...config, include_unknown_executables: e.target.checked })} /> Include unknown executables in Downloads</label>
      </section>
      <section className="rise-in mb-3 rounded-gd border border-[var(--border)] bg-[var(--card)] p-4" style={{ ["--stagger" as string]: 1 }}>
        <h4 className="mb-2 text-sm font-semibold">GitHub</h4>
        <label className="block text-sm">Clone folder (git clone destination; default is Downloads or home)
          <Input value={config.download_dir || ""} onChange={(e) => setConfig({ ...config, download_dir: e.target.value || null })} placeholder="Downloads or home" />
        </label>
        <label className="mt-2 block text-sm">GitHub token (optional, stored locally, never logged)
          <Input type="password" autoComplete="off" value={config.github_token} onChange={(e) => setConfig({ ...config, github_token: e.target.value })} />
        </label>
        <label className="mt-2 flex gap-2 text-sm"><input type="checkbox" checked={config.github_metadata} onChange={(e) => setConfig({ ...config, github_metadata: e.target.checked })} /> Fetch GitHub descriptions (opt-in, no local paths sent)</label>
      </section>
      <section className="rise-in mb-3 rounded-gd border border-[var(--border)] bg-[var(--card)] p-4" style={{ ["--stagger" as string]: 2 }}>
        <h4 className="mb-2 text-sm font-semibold">Appearance</h4>
        <p className="mb-2 text-xs text-[var(--muted)]">Skin changes radius, type, and density — not only the accent hue.</p>
        <label className="mb-3 flex gap-2 text-sm"><input type="checkbox" checked={!!config.skip_intro} onChange={(e) => setConfig({ ...config, skip_intro: e.target.checked })} /> Skip startup animation</label>
        <Button variant="ghost" size="sm" className="mb-3" disabled={prefersReducedMotion()} title={prefersReducedMotion() ? "Reduced motion is on in your system settings, so the intro is skipped" : undefined} onClick={() => window.dispatchEvent(new Event(REPLAY_INTRO_EVENT))}>Preview intro</Button>
        <div className="mb-4 grid grid-cols-2 gap-2">
          {SKINS.map((s) => (
            <button
              key={s.id}
              type="button"
              className={cn(
                "rounded-gd border px-3 py-2 text-left text-sm transition-colors",
                skin === s.id ? "border-[var(--accent)] bg-[var(--accent-soft)]" : "border-[var(--border)] hover:bg-[var(--hover)]",
              )}
              onClick={() => {
                setSkin(s.id);
                setConfig((c) => ({ ...c, skin: s.id }));
                if (s.id === "night") {
                  setTheme("dark");
                  setConfig((c) => ({ ...c, skin: s.id, theme: "dark" }));
                }
              }}
            >
              <div className="font-medium">{s.label}</div>
              <div className="text-[11px] text-[var(--muted)]">{s.hint}</div>
            </button>
          ))}
        </div>
        <div className="mb-2 text-xs text-[var(--muted)]">Accent</div>
        <div className="flex flex-wrap gap-2">
          {ACCENTS.map((a) => (
            <button
              key={a}
              type="button"
              className={cn("h-7 w-7 rounded-full border-2", accent === a ? "border-[var(--text)]" : "border-[var(--border)]")}
              style={{ background: a === "system" ? "conic-gradient(from 90deg, #c45c26, #1f6f8b, #2f6f4e, #b0892e, #6b4c7a, #4a5560)" : undefined }}
              data-accent={a}
              onClick={() => setAccent(a)}
            />
          ))}
        </div>
      </section>
      <div className="flex justify-end gap-2">
        <Button variant="ghost" onClick={onBack}>Back</Button>
        <Button onClick={onSave}>Save and rescan</Button>
      </div>
    </div>
  );
}

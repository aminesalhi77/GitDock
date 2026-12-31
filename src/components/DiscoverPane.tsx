import type { FormEvent } from "react";
import { Eye, Loader2, GitFork, Search } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ToolIcon } from "@/components/ToolIcon";
import { ipc } from "@/lib/ipc";
import { cleanDesc, compactNumber, downloadPercent, formatBytes } from "@/lib/text";
import { cn } from "@/lib/utils";
import type { DiscoverRepo, DownloadProgress, Tool } from "@/lib/types";

/** Progress for a clone or download, with Cancel while it is running. */
export function DownloadBar({ progress, onCancel }: { progress: DownloadProgress | null; onCancel: () => void }) {
  if (!progress || progress.status === "idle") return null;
  const pct = downloadPercent(progress.bytes || 0, progress.total || 0);
  const busy = !["done", "error", "cancelled"].includes(progress.status);
  return (
    <div className="mt-3 rounded-gd border border-[var(--border)] p-3 text-sm">
      <div className="font-medium">{progress.status === "downloading" ? "Downloading" : progress.status === "cloning" ? "Cloning" : progress.status}</div>
      {/* A clone reports object or file counts, not bytes; its message says which. */}
      {progress.status === "cloning" ? null : (
        <div className="mt-1 text-xs text-[var(--muted)]">
          {formatBytes(progress.bytes || 0)}
          {progress.total ? ` / ${formatBytes(progress.total)}` : ""}
          {pct != null ? ` · ${pct}%` : ""}
        </div>
      )}
      <div className="dl-bar mt-2">
        <span style={{ transform: `scaleX(${(pct ?? (busy ? 8 : 100)) / 100})` }} />
      </div>
      {progress.message ? <div className="mt-2 text-xs text-[var(--muted)]">{progress.message}</div> : null}
      {busy ? (
        <Button variant="ghost" size="sm" className="mt-2" onClick={onCancel}>Cancel</Button>
      ) : null}
    </div>
  );
}

export type DiscoverPaneProps = {
  discoverQ: string;
  setDiscoverQ: (q: string) => void;
  discoverChip: string;
  setDiscoverChip: (chip: string) => void;
  discoverBusy: boolean;
  discoverSlow: boolean;
  discoverTried: boolean;
  discoverMode: "trending" | "search";
  discoverHits: DiscoverRepo[];
  selectedDiscover: DiscoverRepo | null;
  setSelectedDiscover: (repo: DiscoverRepo | null) => void;
  rateText: string;
  dl: DownloadProgress | null;
  allTools: Tool[];
  runDiscover: (ev?: FormEvent, chip?: string) => void;
  installRepo: (repo: DiscoverRepo) => void;
};

/** The Discover pane body: search, categories, results, and the download bar. */
export function DiscoverPane({
  discoverQ, setDiscoverQ, discoverChip, setDiscoverChip, discoverBusy, discoverSlow, discoverTried, discoverMode, discoverHits, selectedDiscover, setSelectedDiscover, rateText, dl, allTools, runDiscover, installRepo,
}: DiscoverPaneProps) {
  return (
      <div key="discover" className="pane-in">
        <h2 className="text-2xl font-semibold tracking-tight">Discover</h2>
        <p className="mt-1 text-sm text-[var(--muted)]">
          Search public GitHub repositories. Install runs <span className="font-mono">git clone</span> into your Downloads folder (or home, or the folder in Settings). Nothing is launched automatically. Scanning stays offline.
        </p>
        <form className="mt-4 flex gap-2" onSubmit={runDiscover}>
          <Input
            value={discoverQ}
            onChange={(e) => setDiscoverQ(e.target.value)}
            placeholder="Search GitHub repositories"
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                void runDiscover();
              }
            }}
          />
          <Button type="submit" disabled={discoverBusy}>
            {discoverBusy ? <Loader2 className="h-4 w-4 spin" /> : <Search className="h-4 w-4" />}
            {discoverBusy ? "Searching" : "Search"}
          </Button>
        </form>
        <div className="mt-3 flex gap-2">
          {[
            { id: "all", label: "All" },
            { id: "cli", label: "CLI" },
            { id: "appimages", label: "AppImages" },
            { id: "utilities", label: "Utilities" },
          ].map((c) => (
            <Button
              key={c.id}
              size="sm"
              variant={discoverChip === c.id ? "default" : "ghost"}
              onClick={() => {
                if (discoverQ.trim()) void runDiscover(undefined, c.id);
                else setDiscoverChip(c.id);
              }}
            >
              {c.label}
            </Button>
          ))}
        </div>
        {rateText ? <div className="banner-in mt-3 rounded-gd bg-[var(--accent-soft)] p-2 text-sm">{rateText}</div> : null}
        <DownloadBar progress={dl} onCancel={() => ipc.cancelDownload()} />
        {discoverBusy ? (
          <div className="mt-4" aria-busy="true" aria-live="polite">
            <div className="mb-3 flex items-center gap-2 text-sm text-[var(--muted)]">
              <Loader2 className="h-4 w-4 spin text-[var(--accent)]" />
              {discoverMode === "trending" ? "Loading trending repositories…" : "Searching GitHub…"}
              {discoverSlow ? " Still waiting. GitHub or your network is slow; it will fail with a message if it can't connect." : null}
            </div>
            <div className="grid grid-cols-[repeat(auto-fill,minmax(248px,1fr))] gap-4">
              {Array.from({ length: 8 }).map((_, i) => (
                <div key={i} className="skeleton skin-card" style={{ ["--stagger" as string]: i }}>
                  <div className="skeleton-icon" />
                  <div className="skeleton-line w-2/3" />
                  <div className="skeleton-line w-1/2" />
                  <div className="skeleton-line w-full" />
                  <div className="skeleton-line w-1/3" />
                </div>
              ))}
            </div>
          </div>
        ) : null}
        {!discoverBusy && discoverMode === "trending" && discoverTried && !discoverHits.length ? (
          <p className="mt-8 text-sm text-[var(--muted)]">Trending is unavailable right now. Search for a repository above, or try again in a moment.</p>
        ) : null}
        {!discoverBusy && discoverMode === "search" && discoverTried && !discoverHits.length ? (
          <p className="mt-8 text-sm text-[var(--muted)]">No repositories matched. Try another query, or add a GitHub token in Settings if GitHub rate-limits you.</p>
        ) : null}
        {!discoverBusy && discoverHits.length ? (
          <p className="mt-4 text-sm text-[var(--muted)]">
            {discoverMode === "trending"
              ? "Trending: the most-starred repositories created in the last 30 days."
              : `Results for “${discoverQ.trim()}”.`}
          </p>
        ) : null}
        {!discoverBusy ? (
        <div className="mt-4 grid grid-cols-[repeat(auto-fill,minmax(248px,1fr))] gap-4">
          {discoverHits.map((repo, i) => {
            const blurb = cleanDesc(repo.description, 120);
            const local = allTools.find((t) => t.github_owner === repo.owner && t.github_repo === repo.repo);
            return (
              <article
                key={`${repo.owner}/${repo.repo}`}
                style={{ ["--stagger" as string]: i }}
                className={cn(
                  "card-lift skin-card rise-in flex cursor-pointer flex-col border border-[var(--border)] bg-[var(--card)]",
                  selectedDiscover?.owner === repo.owner && selectedDiscover?.repo === repo.repo && "is-selected",
                )}
                onClick={() => setSelectedDiscover(repo)}
              >
                <div className="flex items-start justify-between gap-2">
                  <ToolIcon
                    tool={local ? { id: local.id, name: local.name, icon_path: local.icon_path, runtime: local.runtime } : { id: "", name: repo.repo, icon_path: null }}
                    kind={repo.language}
                    avatarUrl={local?.icon_path ? null : repo.avatar_url}
                    avatarOwner={repo.owner}
                  />
                  {repo.language ? <span className="rounded-full bg-[var(--hover)] px-2 py-0.5 text-[11px] text-[var(--muted)]">{repo.language}</span> : null}
                </div>
                <div className="mt-3 font-medium leading-tight tracking-tight">{repo.repo}</div>
                <div className="truncate text-xs text-[var(--muted)]">{repo.owner}/{repo.repo}</div>
                <p className="mt-1 min-h-[2.5em] text-sm leading-snug text-[var(--text)] line-clamp-2">
                  {blurb || "No description on GitHub."}
                </p>
                <div className="mt-auto flex flex-wrap items-center gap-2 pt-2 text-xs text-[var(--muted)]">
                  <span>★ {compactNumber(repo.stars ?? 0)}</span>
                  <span className="inline-flex items-center gap-1"><GitFork className="h-3 w-3" />{compactNumber(repo.forks ?? 0)}</span>
                  <span className="inline-flex items-center gap-1" title="Watchers" aria-label="Watchers">
                    <Eye className="h-3 w-3" />{repo.watchers == null ? "–" : compactNumber(repo.watchers)}
                  </span>
                </div>
                <div className="mt-3 flex flex-wrap gap-2" onClick={(e) => e.stopPropagation()}>
                  <Button size="sm" onClick={() => void installRepo(repo)}>Clone</Button>
                  <Button size="sm" variant="ghost" onClick={() => void ipc.openGithubPage(repo.owner, repo.repo, "fork")}>
                    <GitFork className="h-3.5 w-3.5" />Fork
                  </Button>
                </div>
              </article>
            );
          })}
        </div>
        ) : null}
      </div>
  );
}

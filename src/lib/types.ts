export type Tool = {
  id: string;
  name: string;
  path: string;
  kind: string;
  github_owner?: string | null;
  github_repo?: string | null;
  remote_url?: string | null;
  description?: string | null;
  icon_path?: string | null;
  launch_command: string;
  launch_mode: string;
  confidence_score: number;
  trusted: boolean;
  favorite: boolean;
  tags: string[];
  last_seen: string;
  source_scan_root: string;
  runtime?: string;
  clone_count?: number;
  working_dir?: string | null;
  env_vars?: Record<string, string>;
  intent?: string;
  caveat?: string | null;
  citations?: Citation[];
  role?: string;
  framework?: string | null;
  entry_path?: string | null;
  plan_status?: string;
  host_needs?: HostNeed[];
  provenance_kind?: string;
  missing_on_disk?: boolean;
  missing_since?: string | null;
};

export type HostNeed = {
  name: string;
  found: boolean;
};

export type Citation = {
  kind: string;
  path?: string | null;
  note: string;
};

export type ScanStatus = {
  status: string;
  message: string;
  found: number;
  roots?: string[];
  error?: string | null;
  current_root?: string;
  dirs_visited?: number;
  repos_found?: number;
  skipped_dirs?: number;
  phase?: string;
  last_error?: string | null;
};

export type AppConfig = {
  scan_roots: string[];
  include_unknown_executables: boolean;
  github_metadata: boolean;
  github_only: boolean;
  include_other_git: boolean;
  include_local_apps: boolean;
  theme: string;
  accent: string;
  skin?: string;
  watch: boolean;
  bind: string;
  download_dir?: string | null;
  github_token: string;
  skip_intro?: boolean;
};

export type DiscoverRepo = {
  owner: string;
  repo: string;
  description?: string | null;
  stars?: number;
  forks?: number;
  language?: string | null;
  license?: string | null;
  latest_tag?: string | null;
  html_url?: string;
  avatar_url?: string | null;
  /** Watcher count ("Watch" on GitHub). Missing until the watcher lookup for this repo returns. */
  watchers?: number | null;
};

export type RepoWatchers = {
  owner: string;
  repo: string;
  watchers: number;
};

export type DiscoverRelease = {
  tag?: string;
  assets: DiscoverAsset[];
  source_zip_url?: string | null;
};

export type DiscoverAsset = {
  name: string;
  url: string;
  size?: number;
  download_count?: number;
  content_type?: string;
  recommended?: boolean;
  score?: number;
  is_checksum?: boolean;
};

export type DownloadProgress = {
  status: string;
  bytes: number;
  total: number;
  message: string;
  path?: string | null;
  checksum?: string;
};

export const ACCENTS = ["terracotta", "ocean", "forest", "amber", "violet", "slate", "system"] as const;

export const SKINS: { id: string; label: string; hint: string }[] = [
  { id: "paper", label: "Paper", hint: "Cream, 12px, current GitDock" },
  { id: "forge", label: "Forge", hint: "Dense HUD, mono labels, 8px" },
  { id: "garden", label: "Garden", hint: "Soft, roomy, serif titles" },
  { id: "night", label: "Night", hint: "Cinematic dark, orange edge" },
];

export const RUNTIME_LABEL: Record<string, string> = {
  rust: "Rust",
  python: "Python",
  node: "Node",
  go: "Go",
  godot: "Godot",
  shell: "Shell",
  appimage: "AppImage",
  "desktop-entry": "Desktop",
  binary: "CLI",
};

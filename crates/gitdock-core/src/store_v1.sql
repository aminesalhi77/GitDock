CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tools (
    id TEXT PRIMARY KEY,
    record_json TEXT NOT NULL,
    name TEXT NOT NULL,
    path TEXT NOT NULL,
    kind TEXT NOT NULL,
    intent TEXT NOT NULL,
    caveat TEXT,
    trusted INTEGER NOT NULL DEFAULT 1,
    favorite INTEGER NOT NULL DEFAULT 0,
    launch_command TEXT NOT NULL DEFAULT '',
    launch_mode TEXT NOT NULL DEFAULT 'gui',
    runtime TEXT NOT NULL DEFAULT 'binary'
);

CREATE TABLE IF NOT EXISTS run_plans (
    tool_id TEXT PRIMARY KEY,
    command TEXT NOT NULL,
    mode TEXT NOT NULL,
    intent TEXT NOT NULL,
    caveat TEXT,
    FOREIGN KEY (tool_id) REFERENCES tools(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS citations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    tool_id TEXT NOT NULL,
    ord INTEGER NOT NULL DEFAULT 0,
    kind TEXT NOT NULL,
    path TEXT,
    note TEXT NOT NULL,
    FOREIGN KEY (tool_id) REFERENCES tools(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS overrides (
    tool_id TEXT PRIMARY KEY,
    favorite INTEGER,
    trusted INTEGER,
    tags_json TEXT,
    working_dir TEXT,
    env_vars_json TEXT
);

CREATE TABLE IF NOT EXISTS forgotten (
    tool_id TEXT PRIMARY KEY,
    forgotten_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS scan_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at TEXT NOT NULL,
    finished_at TEXT,
    found INTEGER NOT NULL,
    roots_json TEXT NOT NULL,
    error TEXT
);

CREATE INDEX IF NOT EXISTS idx_citations_tool ON citations(tool_id);
CREATE INDEX IF NOT EXISTS idx_tools_intent ON tools(intent);

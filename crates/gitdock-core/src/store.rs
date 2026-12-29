use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension, Transaction};

use crate::error::{Error, Result};
use crate::index::{ToolIndex, UserOverride};
use crate::time::now_iso8601;
use crate::tool::{Citation, Tool};

/// Current schema version applied by [`Store::migrate`].
pub const SCHEMA_VERSION: i64 = 2;

/// Append-only scan history row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanRecord {
    pub id: i64,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub found: i64,
    pub roots_json: String,
    pub error: Option<String>,
}

/// Local SQLite document store. WAL + foreign keys. Never swallows write errors.
pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path).map_err(Error::from)?;
        let store = Self { conn };
        store.configure()?;
        store.migrate()?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().map_err(Error::from)?;
        let store = Self { conn };
        store.configure()?;
        store.migrate()?;
        Ok(store)
    }

    fn configure(&self) -> Result<()> {
        self.conn
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(Error::from)?;
        self.conn
            .pragma_update(None, "foreign_keys", "ON")
            .map_err(Error::from)?;
        self.conn
            .pragma_update(None, "synchronous", "NORMAL")
            .map_err(Error::from)?;
        Ok(())
    }

    fn migrate(&self) -> Result<()> {
        self.conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS schema_migrations (
                    version INTEGER PRIMARY KEY,
                    applied_at TEXT NOT NULL
                );",
            )
            .map_err(Error::from)?;
        let current: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .map_err(Error::from)?;
        if current < 1 {
            self.conn
                .execute_batch(include_str!("store_v1.sql"))
                .map_err(Error::from)?;
            self.conn
                .execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![1i64, now_iso8601()],
                )
                .map_err(Error::from)?;
        }
        let current: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .map_err(Error::from)?;
        if current < 2 {
            self.migrate_v2()?;
            self.conn
                .execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![2i64, now_iso8601()],
                )
                .map_err(Error::from)?;
        }
        Ok(())
    }

    fn migrate_v2(&self) -> Result<()> {
        for sql in [
            "ALTER TABLE tools ADD COLUMN provenance_kind TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE tools ADD COLUMN missing_on_disk INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE tools ADD COLUMN github_key TEXT",
            "ALTER TABLE tools ADD COLUMN missing_since TEXT",
            "ALTER TABLE tools ADD COLUMN remote_url TEXT",
            "ALTER TABLE tools ADD COLUMN last_seen_at TEXT",
        ] {
            match self.conn.execute(sql, []) {
                Ok(_) => {}
                Err(e) if e.to_string().contains("duplicate column name") => {}
                Err(e) => return Err(Error::from(e)),
            }
        }
        self.conn
            .execute_batch(
                "CREATE INDEX IF NOT EXISTS idx_tools_github_key ON tools(github_key);
                 CREATE INDEX IF NOT EXISTS idx_tools_missing ON tools(missing_on_disk);",
            )
            .map_err(Error::from)?;
        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64> {
        self.conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .map_err(Error::from)
    }

    pub fn load_index(&self) -> Result<ToolIndex> {
        let version = 1u32;
        let last_scan: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM meta WHERE key = 'last_scan'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(Error::from)?;

        let mut tools = Vec::new();
        let mut stmt = self
            .conn
            .prepare("SELECT record_json FROM tools ORDER BY name COLLATE NOCASE")
            .map_err(Error::from)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(Error::from)?;
        for row in rows {
            let json = row.map_err(Error::from)?;
            let tool: Tool = serde_json::from_str(&json)?;
            tools.push(tool);
        }

        let mut overrides = std::collections::HashMap::new();
        let mut stmt = self
            .conn
            .prepare(
                "SELECT tool_id, favorite, trusted, tags_json, working_dir, env_vars_json FROM overrides",
            )
            .map_err(Error::from)?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                ))
            })
            .map_err(Error::from)?;
        for row in rows {
            let (id, favorite, trusted, tags_json, working_dir, env_vars_json) =
                row.map_err(Error::from)?;
            let tags = tags_json
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok());
            let env_vars = env_vars_json
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok());
            overrides.insert(
                id,
                UserOverride {
                    favorite: favorite.map(|v| v != 0),
                    trusted: trusted.map(|v| v != 0),
                    tags,
                    working_dir,
                    env_vars,
                },
            );
        }

        let mut forgotten = Vec::new();
        let mut stmt = self
            .conn
            .prepare("SELECT tool_id FROM forgotten ORDER BY forgotten_at")
            .map_err(Error::from)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(Error::from)?;
        for row in rows {
            forgotten.push(row.map_err(Error::from)?);
        }

        Ok(ToolIndex {
            version,
            last_scan,
            tools,
            overrides,
            forgotten,
        })
    }

    /// Replace tools / run plans / citations / overrides / forgotten in one transaction.
    pub fn replace_index(&mut self, idx: &ToolIndex) -> Result<()> {
        let tx = self.conn.transaction().map_err(Error::from)?;
        replace_index_tx(&tx, idx)?;
        tx.commit().map_err(Error::from)?;
        Ok(())
    }

    pub fn record_scan(&mut self, rec: &ScanRecord) -> Result<i64> {
        self.conn
            .execute(
                "INSERT INTO scan_history (started_at, finished_at, found, roots_json, error)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    rec.started_at,
                    rec.finished_at,
                    rec.found,
                    rec.roots_json,
                    rec.error
                ],
            )
            .map_err(Error::from)?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn scan_history(&self, limit: usize) -> Result<Vec<ScanRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, started_at, finished_at, found, roots_json, error
                 FROM scan_history ORDER BY id DESC LIMIT ?1",
            )
            .map_err(Error::from)?;
        let rows = stmt
            .query_map(params![limit as i64], |row| {
                Ok(ScanRecord {
                    id: row.get(0)?,
                    started_at: row.get(1)?,
                    finished_at: row.get(2)?,
                    found: row.get(3)?,
                    roots_json: row.get(4)?,
                    error: row.get(5)?,
                })
            })
            .map_err(Error::from)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(Error::from)?);
        }
        Ok(out)
    }
}

fn replace_index_tx(tx: &Transaction<'_>, idx: &ToolIndex) -> Result<()> {
    tx.execute("DELETE FROM citations", []).map_err(Error::from)?;
    tx.execute("DELETE FROM run_plans", []).map_err(Error::from)?;
    tx.execute("DELETE FROM tools", []).map_err(Error::from)?;
    tx.execute("DELETE FROM overrides", []).map_err(Error::from)?;
    tx.execute("DELETE FROM forgotten", []).map_err(Error::from)?;

    let last = idx
        .last_scan
        .clone()
        .unwrap_or_else(now_iso8601);
    tx.execute(
        "INSERT INTO meta (key, value) VALUES ('last_scan', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![last],
    )
    .map_err(Error::from)?;

    for tool in &idx.tools {
        insert_tool_tx(tx, tool)?;
    }
    for (id, over) in &idx.overrides {
        let tags = over
            .tags
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        let env = over
            .env_vars
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        tx.execute(
            "INSERT INTO overrides (tool_id, favorite, trusted, tags_json, working_dir, env_vars_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                over.favorite.map(i64::from),
                over.trusted.map(i64::from),
                tags,
                over.working_dir,
                env
            ],
        )
        .map_err(Error::from)?;
    }
    for id in &idx.forgotten {
        tx.execute(
            "INSERT INTO forgotten (tool_id, forgotten_at) VALUES (?1, ?2)",
            params![id, now_iso8601()],
        )
        .map_err(Error::from)?;
    }
    Ok(())
}

fn insert_tool_tx(tx: &Transaction<'_>, tool: &Tool) -> Result<()> {
    let record = serde_json::to_string(tool)?;
    let github_key = tool.github_key();
    tx.execute(
        "INSERT INTO tools (
            id, record_json, name, path, kind, intent, caveat, trusted, favorite,
            launch_command, launch_mode, runtime, provenance_kind, missing_on_disk,
            github_key, missing_since, remote_url, last_seen_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
        params![
            tool.id,
            record,
            tool.name,
            tool.path,
            tool.kind.as_str(),
            tool.intent.as_str(),
            tool.caveat,
            i64::from(tool.trusted),
            i64::from(tool.favorite),
            tool.launch_command,
            tool.launch_mode.as_str(),
            tool.runtime.as_str(),
            tool.provenance_kind,
            i64::from(tool.missing_on_disk),
            github_key,
            tool.missing_since,
            tool.remote_url,
            tool.last_seen,
        ],
    )
    .map_err(Error::from)?;
    tx.execute(
        "INSERT INTO run_plans (tool_id, command, mode, intent, caveat)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            tool.id,
            tool.launch_command,
            tool.launch_mode.as_str(),
            tool.intent.as_str(),
            tool.caveat
        ],
    )
    .map_err(Error::from)?;
    for (i, c) in tool.citations.iter().enumerate() {
        insert_citation_tx(tx, &tool.id, i as i64, c)?;
    }
    Ok(())
}

fn insert_citation_tx(tx: &Transaction<'_>, tool_id: &str, ord: i64, c: &Citation) -> Result<()> {
    tx.execute(
        "INSERT INTO citations (tool_id, ord, kind, path, note) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![tool_id, ord, c.kind, c.path, c.note],
    )
    .map_err(Error::from)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::ToolIndex;
    use crate::plan::{plan_manifest, RepoFacts};
    use crate::host::HostProfile;
    use crate::tool::{LaunchMode, RunIntent, ToolKind};

    fn sample(id: &str) -> Tool {
        Tool {
            id: id.into(),
            name: id.into(),
            path: format!("/tmp/{id}"),
            kind: ToolKind::Repo,
            launch_command: "cargo run".into(),
            launch_mode: LaunchMode::Terminal,
            intent: RunIntent::Cli,
            caveat: None,
            citations: vec![Citation {
                kind: "manifest".into(),
                path: Some("Cargo.toml".into()),
                note: "Cargo package".into(),
            }],
            trusted: true,
            favorite: false,
            last_seen: "2020-01-01T00:00:00Z".into(),
            source_scan_root: "/tmp".into(),
            ..Tool::default()
        }
    }

    #[test]
    fn migrate_applies_v1() {
        let store = Store::open_in_memory().unwrap();
        assert_eq!(store.schema_version().unwrap(), SCHEMA_VERSION);
        let n: i64 = store
            .conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('tools') WHERE name = 'github_key'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn run_plan_round_trip() {
        let mut store = Store::open_in_memory().unwrap();
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let mut t = sample("hello");
        t.favorite = true;
        t.caveat = Some("ok".into());
        t.plan_status = "ready".into();
        t.role = "cli".into();
        t.entry_path = Some("Cargo.toml".into());
        t.host_needs = vec![crate::tool::HostNeed {
            name: "Cargo".into(),
            found: true,
        }];
        idx.tools.push(t);
        idx.last_scan = Some("2024-01-01T00:00:00Z".into());
        store.replace_index(&idx).unwrap();
        let loaded = store.load_index().unwrap();
        let got = loaded.get("hello").unwrap();
        assert_eq!(got.launch_command, "cargo run");
        assert_eq!(got.intent, RunIntent::Cli);
        assert_eq!(got.caveat.as_deref(), Some("ok"));
        assert!(got.favorite);
        assert_eq!(got.citations.len(), 1);
        assert_eq!(got.citations[0].note, "Cargo package");
        assert_eq!(loaded.last_scan.as_deref(), Some("2024-01-01T00:00:00Z"));
        assert_eq!(got.plan_status, "ready");
        assert_eq!(got.role, "cli");
        assert_eq!(got.entry_path.as_deref(), Some("Cargo.toml"));
        assert_eq!(got.host_needs.len(), 1);
        assert_eq!(got.host_needs[0].name, "Cargo");
        assert!(got.host_needs[0].found);
    }

    #[test]
    fn plan_persists_godot_inspect() {
        let mut facts = RepoFacts {
            root: "/tmp/repo".into(),
            has_readme: true,
            ..RepoFacts::default()
        };
        facts.godot_project = Some("/tmp/repo/game/project.godot".into());
        let plan = plan_manifest(&facts, &HostProfile::empty());
        assert!(plan.command.is_empty());
        assert_eq!(plan.intent, RunIntent::GuiGame);
        let mut store = Store::open_in_memory().unwrap();
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.tools.push(Tool {
            id: "godot".into(),
            name: "Deck".into(),
            path: "/tmp/repo".into(),
            kind: ToolKind::Repo,
            launch_command: plan.command.clone(),
            launch_mode: plan.mode,
            intent: plan.intent,
            caveat: plan.caveat.clone(),
            citations: plan.citations.clone(),
            ..Tool::default()
        });
        store.replace_index(&idx).unwrap();
        let got = store.load_index().unwrap().get("godot").unwrap().clone();
        assert!(got.launch_command.is_empty());
        assert_eq!(got.intent, RunIntent::GuiGame);
        assert!(got.caveat.as_deref().unwrap_or("").contains("install Godot"));
        assert!(got.citations.iter().any(|c| c.note.contains("Godot") || c.path.as_deref().unwrap_or("").contains("project.godot")));
    }

    #[test]
    fn scan_history_appends() {
        let mut store = Store::open_in_memory().unwrap();
        let id = store
            .record_scan(&ScanRecord {
                id: 0,
                started_at: "2024-01-01T00:00:00Z".into(),
                finished_at: Some("2024-01-01T00:00:01Z".into()),
                found: 3,
                roots_json: "[\"/tmp\"]".into(),
                error: None,
            })
            .unwrap();
        assert!(id > 0);
        let hist = store.scan_history(10).unwrap();
        assert_eq!(hist.len(), 1);
        assert_eq!(hist[0].found, 3);
    }

    #[test]
    fn replace_index_is_atomic_on_parseable_payload() {
        let mut store = Store::open_in_memory().unwrap();
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.tools.push(sample("a"));
        store.replace_index(&idx).unwrap();
        idx.tools.push(sample("b"));
        store.replace_index(&idx).unwrap();
        let loaded = store.load_index().unwrap();
        assert_eq!(loaded.tools.len(), 2);
    }

    #[test]
    fn html_readme_prose_round_trips() {
        let prose = crate::scan::first_paragraph(
            "<h1>CyberChef</h1>\n\nCyberChef is a simple, intuitive web app for carrying out all manner of &quot;cyber&quot; operations.\n",
        )
        .unwrap();
        assert!(prose.contains("simple, intuitive web app"));
        assert!(prose.contains("\"cyber\""));
        let mut store = Store::open_in_memory().unwrap();
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let mut t = sample("docs");
        t.description = Some(prose.clone());
        t.intent = RunIntent::DocsOnly;
        t.launch_command.clear();
        t.caveat = Some("Docs-only repository".into());
        idx.tools.push(t);
        store.replace_index(&idx).unwrap();
        let got = store.load_index().unwrap().get("docs").unwrap().clone();
        assert_eq!(got.description.as_deref(), Some(prose.as_str()));
        assert_eq!(got.intent, RunIntent::DocsOnly);
    }

    #[test]
    fn catalog_keeps_missing_github_link_columns() {
        let mut store = Store::open_in_memory().unwrap();
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let mut t = sample("gone");
        t.github_owner = Some("acme".into());
        t.github_repo = Some("hello".into());
        t.remote_url = Some("https://github.com/acme/hello".into());
        t.provenance_kind = "git_origin".into();
        t.missing_on_disk = true;
        t.missing_since = Some("2024-01-02T00:00:00Z".into());
        t.tags = vec!["github".into()];
        idx.tools.push(t);
        store.replace_index(&idx).unwrap();
        let got = store.load_index().unwrap().get("gone").unwrap().clone();
        assert!(got.missing_on_disk);
        assert_eq!(got.missing_since.as_deref(), Some("2024-01-02T00:00:00Z"));
        assert_eq!(got.provenance_kind, "git_origin");
        assert_eq!(got.github_key().as_deref(), Some("acme/hello"));
        let key: String = store
            .conn
            .query_row(
                "SELECT github_key FROM tools WHERE id = 'gone'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(key, "acme/hello");
    }
}

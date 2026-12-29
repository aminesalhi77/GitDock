use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::index::{UserOverride, ToolIndex};
use crate::time::now_iso8601;
use crate::tool::Tool;

const CATALOG_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub version: u32,
    pub exported_at: String,
    #[serde(default)]
    pub scan_roots: Vec<PathBuf>,
    #[serde(default)]
    pub include_unknown_executables: bool,
    #[serde(default)]
    pub github_metadata: bool,
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub overrides: HashMap<String, UserOverride>,
    #[serde(default)]
    pub forgotten: Vec<String>,
    #[serde(default)]
    pub entries: Vec<CatalogEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub path: String,
    #[serde(default)]
    pub last_seen: String,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportReport {
    pub overrides_merged: usize,
    pub forgotten_added: usize,
    pub roots_added: usize,
    pub paths_kept_local: usize,
    pub paths_updated: usize,
}

pub fn export_catalog(cfg: &AppConfig, idx: &ToolIndex) -> Catalog {
    Catalog {
        version: CATALOG_VERSION,
        exported_at: now_iso8601(),
        scan_roots: cfg.scan_roots.clone(),
        include_unknown_executables: cfg.include_unknown_executables,
        github_metadata: cfg.github_metadata,
        theme: Some(cfg.theme.clone()),
        overrides: idx.overrides.clone(),
        forgotten: idx.forgotten.clone(),
        entries: idx
            .tools
            .iter()
            .map(|t| CatalogEntry {
                id: t.id.clone(),
                path: t.path.clone(),
                last_seen: t.last_seen.clone(),
                name: Some(t.name.clone()),
            })
            .collect(),
    }
}

/// Merge `incoming` into local index + config.
/// Existing on-disk local paths are never replaced. Scan-root flags stay local;
/// roots are unioned. Overrides merge with local `Some` winning per field.
pub fn import_catalog(cfg: &mut AppConfig, idx: &mut ToolIndex, incoming: Catalog) -> ImportReport {
    let mut report = ImportReport::default();

    if cfg.scan_roots.is_empty() && !incoming.scan_roots.is_empty() {
        cfg.scan_roots = crate::paths::default_scan_roots();
    }
    for root in incoming.scan_roots {
        if !root.as_os_str().is_empty() && !cfg.scan_roots.iter().any(|r| r == &root) {
            cfg.scan_roots.push(root);
            report.roots_added += 1;
        }
    }

    for id in incoming.forgotten {
        if !idx.forgotten.iter().any(|f| f == &id) {
            idx.forgotten.push(id);
            report.forgotten_added += 1;
        }
    }

    for (id, incoming_over) in incoming.overrides {
        match idx.overrides.get(&id).cloned() {
            Some(local) => {
                idx.overrides
                    .insert(id.clone(), merge_override(&local, &incoming_over));
                report.overrides_merged += 1;
            }
            None => {
                idx.overrides.insert(id, incoming_over);
                report.overrides_merged += 1;
            }
        }
    }

    for entry in incoming.entries {
        merge_entry_path(idx, &entry, &mut report);
    }

    let overs = idx.overrides.clone();
    for tool in idx.tools.iter_mut() {
        if let Some(over) = overs.get(&tool.id) {
            crate::index::apply_override(tool, over);
        }
    }

    report
}

fn merge_entry_path(idx: &mut ToolIndex, entry: &CatalogEntry, report: &mut ImportReport) {
    let Some(tool) = idx.tools.iter_mut().find(|t| t.id == entry.id) else {
        return;
    };
    let local = PathBuf::from(&tool.path);
    let incoming = PathBuf::from(&entry.path);
    if local.exists() {
        report.paths_kept_local += 1;
        return;
    }
    if incoming.exists() && incoming != local {
        tool.path = entry.path.clone();
        report.paths_updated += 1;
    }
}

fn merge_override(local: &UserOverride, incoming: &UserOverride) -> UserOverride {
    UserOverride {
        favorite: local.favorite.or(incoming.favorite),
        trusted: local.trusted.or(incoming.trusted),
        tags: union_opt(&local.tags, &incoming.tags),
        working_dir: local
            .working_dir
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| incoming.working_dir.clone()),
        env_vars: local.env_vars.clone().or_else(|| incoming.env_vars.clone()),
        custom_tags: union_opt(&local.custom_tags, &incoming.custom_tags),
    }
}

fn union_opt(a: &Option<Vec<String>>, b: &Option<Vec<String>>) -> Option<Vec<String>> {
    match (a, b) {
        (None, None) => None,
        (Some(x), None) => Some(x.clone()),
        (None, Some(y)) => Some(y.clone()),
        (Some(x), Some(y)) => {
            let mut out = x.clone();
            for t in y {
                if !out.iter().any(|o| o == t) {
                    out.push(t.clone());
                }
            }
            Some(out)
        }
    }
}

pub fn catalog_to_json(c: &Catalog) -> crate::error::Result<String> {
    Ok(serde_json::to_string_pretty(c)?)
}

pub fn catalog_from_json(text: &str) -> crate::error::Result<Catalog> {
    Ok(serde_json::from_str(text)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::{LaunchMode, ToolKind};
    use std::fs;

    fn sample(id: &str, path: &str) -> Tool {
        Tool {
            id: id.into(),
            name: id.into(),
            path: path.into(),
            kind: ToolKind::Repo,
            launch_mode: LaunchMode::Gui,
            last_seen: "2020-01-01T00:00:00Z".into(),
            ..Tool::default()
        }
    }

    fn tmp_file(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("gitdock-cat-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join(name);
        fs::write(&p, b"x").unwrap();
        p
    }

    #[test]
    fn export_contains_overrides_and_roots() {
        let mut cfg = AppConfig::default();
        cfg.scan_roots = vec![PathBuf::from("/home/me/Projects")];
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.upsert_scanned(vec![sample("a", "/tmp/a")]);
        idx.set_favorite("a", true);
        idx.set_custom_tags("a", vec!["work".into()]);
        let cat = export_catalog(&cfg, &idx);
        assert_eq!(cat.scan_roots.len(), 1);
        assert!(cat.overrides.get("a").unwrap().favorite == Some(true));
        assert_eq!(cat.entries.len(), 1);
        let json = catalog_to_json(&cat).unwrap();
        let back = catalog_from_json(&json).unwrap();
        assert_eq!(back.entries[0].id, "a");
    }

    #[test]
    fn import_keeps_existing_local_path() {
        let local = tmp_file("local-bin");
        let incoming_path = tmp_file("incoming-bin");
        let mut cfg = AppConfig::default();
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.upsert_scanned(vec![sample("a", &local.to_string_lossy())]);
        let mut incoming = Catalog {
            version: 1,
            exported_at: now_iso8601(),
            scan_roots: vec![PathBuf::from("/other/root")],
            include_unknown_executables: true,
            github_metadata: true,
            theme: Some("dark".into()),
            overrides: HashMap::new(),
            forgotten: vec!["gone".into()],
            entries: vec![CatalogEntry {
                id: "a".into(),
                path: incoming_path.to_string_lossy().into_owned(),
                last_seen: "2099-01-01T00:00:00Z".into(),
                name: Some("a".into()),
            }],
        };
        incoming.overrides.insert(
            "a".into(),
            UserOverride {
                favorite: Some(true),
                custom_tags: Some(vec!["lab".into()]),
                ..UserOverride::default()
            },
        );
        let report = import_catalog(&mut cfg, &mut idx, incoming);
        assert_eq!(idx.get("a").unwrap().path, local.to_string_lossy());
        assert!(report.paths_kept_local >= 1);
        assert_eq!(report.roots_added, 1);
        assert_eq!(cfg.theme, "system"); // local theme not overwritten
        assert!(!cfg.github_metadata); // local flag kept
        assert_eq!(idx.get("a").unwrap().favorite, true);
        assert!(idx.get("a").unwrap().custom_tags.iter().any(|t| t == "lab"));
        let _ = fs::remove_dir_all(local.parent().unwrap());
        let _ = fs::remove_dir_all(incoming_path.parent().unwrap());
    }

    #[test]
    fn import_updates_path_when_local_missing() {
        let incoming_path = tmp_file("only-incoming");
        let mut cfg = AppConfig::default();
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.upsert_scanned(vec![sample("a", "/tmp/gitdock-definitely-missing-path")]);
        let incoming = Catalog {
            version: 1,
            exported_at: now_iso8601(),
            scan_roots: vec![],
            include_unknown_executables: false,
            github_metadata: false,
            theme: None,
            overrides: HashMap::new(),
            forgotten: vec![],
            entries: vec![CatalogEntry {
                id: "a".into(),
                path: incoming_path.to_string_lossy().into_owned(),
                last_seen: "2024-01-01T00:00:00Z".into(),
                name: Some("a".into()),
            }],
        };
        let report = import_catalog(&mut cfg, &mut idx, incoming);
        assert_eq!(report.paths_updated, 1);
        assert_eq!(idx.get("a").unwrap().path, incoming_path.to_string_lossy());
        let _ = fs::remove_dir_all(incoming_path.parent().unwrap());
    }
}

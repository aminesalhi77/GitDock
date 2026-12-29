//! Offline heuristic ranking and classification.
//!
//! Deterministic TF-IDF over local tool metadata. No network, no LLM,
//! and nothing is executed from a scanned repo.

use std::collections::{HashMap, HashSet};

use crate::tool::Tool;

const STOP: &[&str] = &[
    "a", "an", "the", "of", "for", "and", "or", "to", "in", "on", "at", "by", "with",
];

/// Lowercase alphanumeric tokens of length >= 2, excluding stopwords.
pub fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            cur.push(c.to_ascii_lowercase());
        } else if !cur.is_empty() {
            push_token(&mut out, &mut cur);
        }
    }
    if !cur.is_empty() {
        push_token(&mut out, &mut cur);
    }
    out
}

fn push_token(out: &mut Vec<String>, cur: &mut String) {
    let keep = cur.len() >= 2 && !STOP.iter().any(|s| *s == cur.as_str());
    if keep {
        out.push(std::mem::take(cur));
    } else {
        cur.clear();
    }
}

fn tool_blob(t: &Tool) -> String {
    let mut s = String::new();
    s.push_str(&t.name);
    s.push(' ');
    s.push_str(&t.path);
    s.push(' ');
    s.push_str(&t.role);
    s.push(' ');
    if let Some(d) = &t.description {
        s.push_str(d);
        s.push(' ');
    }
    if let Some(f) = &t.framework {
        s.push_str(f);
        s.push(' ');
    }
    if let Some(o) = &t.github_owner {
        s.push_str(o);
        s.push(' ');
    }
    if let Some(r) = &t.github_repo {
        s.push_str(r);
        s.push(' ');
    }
    for tag in &t.tags {
        s.push_str(tag);
        s.push(' ');
    }
    s
}

/// Heuristic role from local metadata (never runs the repo).
pub fn classify_repo(t: &Tool) -> &'static str {
    if !t.role.is_empty() {
        return match t.role.as_str() {
            "cli" => "cli",
            "gui" => "gui",
            "game" => "game",
            "web" => "web",
            "library" => "library",
            "docs" => "docs",
            _ => classify_blob(&tool_blob(t)),
        };
    }
    classify_blob(&tool_blob(t))
}

fn classify_blob(blob: &str) -> &'static str {
    let b = blob.to_ascii_lowercase();
    if b.contains("godot") || b.contains("game") || b.contains("unity") {
        return "game";
    }
    if b.contains("vite")
        || b.contains("next")
        || b.contains("react")
        || b.contains("svelte")
        || b.contains("devserver")
        || b.contains("dev-server")
    {
        return "web";
    }
    if b.contains("docs-only") || (b.contains("readme") && !b.contains("cli")) {
        return "docs";
    }
    if b.contains("library") || (b.contains("crate") && b.contains("lib")) {
        return "library";
    }
    if b.contains("cli")
        || b.contains("clap")
        || b.contains("cobra")
        || b.contains("terminal")
        || b.contains("cmd")
    {
        return "cli";
    }
    if b.contains("gui") || b.contains("gtk") || b.contains("egui") || b.contains("tauri") {
        return "gui";
    }
    "cli"
}

fn tfidf(query: &[String], doc: &[String], df: &HashMap<String, u32>, n: f64) -> f64 {
    if doc.is_empty() || query.is_empty() {
        return 0.0;
    }
    let mut tf: HashMap<&str, u32> = HashMap::new();
    for t in doc {
        *tf.entry(t.as_str()).or_insert(0) += 1;
    }
    let len = doc.len() as f64;
    let mut score = 0.0;
    let mut seen = HashSet::new();
    for q in query {
        if !seen.insert(q.as_str()) {
            continue;
        }
        let f = *tf.get(q.as_str()).unwrap_or(&0) as f64;
        if f == 0.0 {
            continue;
        }
        let d = f64::from(*df.get(q).unwrap_or(&0));
        let idf = ((n + 1.0) / (d + 1.0)).ln() + 1.0;
        score += (f / len) * idf;
    }
    score
}

/// Sort `tools` by TF-IDF against `query` (descending). Stable on ties.
pub fn rank_tools(query: &str, tools: &mut [Tool]) {
    let q = tokenize(query);
    if q.is_empty() || tools.len() < 2 {
        return;
    }
    let docs: Vec<Vec<String>> = tools.iter().map(|t| tokenize(&tool_blob(t))).collect();
    let n = docs.len() as f64;
    let mut df: HashMap<String, u32> = HashMap::new();
    for doc in &docs {
        let mut once = HashSet::new();
        for t in doc {
            if once.insert(t.as_str()) {
                *df.entry(t.clone()).or_insert(0) += 1;
            }
        }
    }
    let mut scored: Vec<(i64, usize)> = docs
        .iter()
        .enumerate()
        .map(|(i, doc)| {
            let mut s = tfidf(&q, doc, &df, n);
            if classify_repo(&tools[i]) == query.trim().to_ascii_lowercase() {
                s += 1.0;
            }
            ((s * 1_000_000.0).round() as i64, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let original = tools.to_vec();
    for (slot, (_, src)) in scored.into_iter().enumerate() {
        tools[slot] = original[src].clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::{LaunchMode, ToolKind};

    fn sample(id: &str, desc: &str) -> Tool {
        Tool {
            id: id.into(),
            name: id.into(),
            path: format!("/tmp/{id}"),
            kind: ToolKind::Repo,
            description: Some(desc.into()),
            launch_command: String::new(),
            launch_mode: LaunchMode::Gui,
            ..Tool::default()
        }
    }

    #[test]
    fn tokenize_drops_stopwords_and_splits() {
        assert_eq!(
            tokenize("The Nuclei CLI for scans"),
            vec!["nuclei", "cli", "scans"]
        );
    }

    #[test]
    fn rank_puts_lexical_match_first() {
        let mut tools = vec![
            sample("other", "generic helper"),
            sample("nuclei", "Go CLI scanner nuclei templates"),
            sample("notes", "markdown notes"),
        ];
        rank_tools("nuclei", &mut tools);
        assert_eq!(tools[0].id, "nuclei");
    }

    #[test]
    fn classify_godot_as_game() {
        let t = sample("deck", "Godot 4 card game");
        assert_eq!(classify_repo(&t), "game");
        let cli = sample("rg", "ripgrep CLI search");
        assert_eq!(classify_repo(&cli), "cli");
    }
}

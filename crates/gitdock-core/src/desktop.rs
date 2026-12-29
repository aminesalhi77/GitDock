use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::scan::split_exec;
use crate::tool::{LaunchMode, Tool};

pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let s = out.trim_matches('-').to_string();
    if s.is_empty() {
        "tool".into()
    } else {
        s
    }
}

/// Escape a single Exec argument per the Freedesktop Desktop Entry Spec.
pub fn quote_exec_arg(arg: &str) -> String {
    let needs_quote = arg.chars().any(|c| {
        c.is_whitespace()
            || "\"'\\><~|&;$*?(){}#`".contains(c)
            || c == '\t'
            || c == '\n'
    });
    if !needs_quote {
        return escape_percent(arg);
    }
    let mut inner = String::new();
    for c in arg.chars() {
        match c {
            '"' | '\\' | '`' | '$' => {
                inner.push('\\');
                inner.push(c);
            }
            '\n' => inner.push_str("\\n"),
            '%' => inner.push_str("%%"),
            _ => inner.push(c),
        }
    }
    format!("\"{inner}\"")
}

pub fn escape_percent(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            match chars.peek().copied() {
                Some('%') => {
                    chars.next();
                    out.push_str("%%");
                }
                Some(code) if "fFuUdDnNickvm".contains(code) => {
                    out.push('%');
                    out.push(code);
                    chars.next();
                }
                _ => out.push_str("%%"),
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn format_exec_line(command: &str) -> String {
    let argv = split_exec(command);
    if argv.is_empty() {
        return escape_percent(command);
    }
    argv.iter()
        .map(|a| quote_exec_arg(a))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn desktop_body(tool: &Tool) -> String {
    let exec = if tool.launch_command.trim().is_empty() {
        // Inspect fallback: open the tool path. Quote so spaces stay one argv.
        format!("xdg-open {}", quote_exec_arg(&tool.path))
    } else {
        format_exec_line(&tool.launch_command)
    };
    let icon = tool
        .icon_path
        .as_deref()
        .filter(|p| Path::new(p).exists())
        .map_or_else(
            || {
                match tool.kind {
                    crate::tool::ToolKind::Repo => "folder-development",
                    crate::tool::ToolKind::Appimage => "application-x-executable",
                    crate::tool::ToolKind::Script | crate::tool::ToolKind::Binary
                        if tool.launch_mode == LaunchMode::Terminal =>
                    {
                        "utilities-terminal"
                    }
                    _ => "application-x-executable",
                }
                .to_string()
            },
            ToOwned::to_owned,
        );
    let comment = tool
        .description
        .as_deref()
        .unwrap_or("Launched from GitDock");
    let comment = comment.replace('\n', " ");
    let terminal = if tool.launch_mode == LaunchMode::Terminal {
        "true"
    } else {
        "false"
    };
    let path_line = tool
        .working_dir
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|p| format!("Path={p}\n"))
        .unwrap_or_default();
    format!(
        "\
[Desktop Entry]
Type=Application
Name={name}
Comment={comment}
Exec={exec}
Icon={icon}
Terminal={terminal}
{path_line}Categories=Development;
StartupNotify=false
",
        name = tool.name
    )
}

pub fn desktop_file_path(tool: &Tool) -> PathBuf {
    crate::platform::linux::applications_dir()
        .join(format!("gitdock-{}.desktop", slugify(&tool.name)))
}

pub fn create_desktop_icon(tool: &Tool, also_desktop: bool) -> Result<PathBuf> {
    crate::platform::pin_tool(tool, also_desktop)
}

pub fn validate_desktop(body: &str) -> Result<()> {
    if !body.contains("Type=Application") {
        return Err(Error::new("desktop file missing Type=Application"));
    }
    if !body.contains("Name=") {
        return Err(Error::new("desktop file missing Name="));
    }
    let exec_line = body.lines().find(|l| l.starts_with("Exec="));
    let Some(exec_line) = exec_line else {
        return Err(Error::new("desktop file missing Exec="));
    };
    let exec = &exec_line[5..];
    // Unescaped % that is not a valid field code is illegal.
    let mut chars = exec.chars().peekable();
    let mut in_quote = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => in_quote = !in_quote,
            '\\' if in_quote => {
                let _ = chars.next();
            }
            '%' => match chars.peek().copied() {
                Some('%') => {
                    chars.next();
                }
                Some(code) if "fFuUdDnNickvm".contains(code) => {
                    chars.next();
                }
                _ => {
                    return Err(Error::new(format!(
                        "unescaped % in Exec= is not a valid field code: {exec}"
                    )));
                }
            },
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::{LaunchMode, Tool, ToolKind};

    fn tool_with_cmd(cmd: &str) -> Tool {
        Tool {
            id: "id".into(),
            name: "Cool Tool".into(),
            path: "/opt/Cool Tool/bin".into(),
            kind: ToolKind::Binary,
            github_owner: None,
            github_repo: None,
            remote_url: None,
            description: Some("A thing".into()),
            icon_path: None,
            launch_command: cmd.into(),
            launch_mode: LaunchMode::Gui,
            confidence_score: 0.9,
            trusted: true,
            favorite: false,
            tags: vec![],
            last_seen: "2020-01-01T00:00:00Z".into(),
            source_scan_root: "/opt".into(),
            ..Tool::default()
        }
    }

    #[test]
    fn slug_is_stable() {
        assert_eq!(slugify("Cool Tool"), "cool-tool");
        assert_eq!(slugify("***"), "tool");
    }

    #[test]
    fn exec_escapes_spaces_and_percent() {
        let line = format_exec_line(r#""/opt/Cool Tool/app""#);
        assert!(line.contains('\"'), "{line}");
        assert!(line.contains("Cool Tool"), "{line}");
        let pct = quote_exec_arg("100%");
        assert!(pct.contains("100%%"), "{pct}");
        let field = escape_percent("foo %f bar");
        assert_eq!(field, "foo %f bar");
        let bad = escape_percent("foo %z");
        assert_eq!(bad, "foo %%z");
    }

    #[test]
    fn generated_desktop_validates() {
        let t = tool_with_cmd("/usr/bin/true");
        let body = desktop_body(&t);
        validate_desktop(&body).unwrap();
        assert!(body.contains("Categories=Development;"));
        assert!(body.contains("Type=Application"));
        assert!(body.contains("Terminal=false"));
    }

    #[test]
    fn percent_in_path_is_escaped() {
        let t = tool_with_cmd("/tmp/100%/bin");
        let body = desktop_body(&t);
        validate_desktop(&body).unwrap();
        assert!(body.contains("100%%"), "{body}");
    }

    #[test]
    fn empty_launch_pins_quoted_xdg_open() {
        let mut t = tool_with_cmd("");
        t.path = "/opt/Cool Tool/game".into();
        let body = desktop_body(&t);
        validate_desktop(&body).unwrap();
        assert!(
            body.contains(r#"Exec=xdg-open "/opt/Cool Tool/game""#),
            "{body}"
        );
    }

    #[test]
    fn desktop_includes_working_dir_path() {
        let mut t = tool_with_cmd("/usr/bin/true");
        t.working_dir = Some("/opt/Cool Tool".into());
        let body = desktop_body(&t);
        validate_desktop(&body).unwrap();
        assert!(body.contains("Path=/opt/Cool Tool"), "{body}");
    }
}

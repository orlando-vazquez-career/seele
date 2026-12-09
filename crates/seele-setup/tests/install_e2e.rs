//! E2E tests for the setup wizard. Each test uses a tempdir as
//! `home_override` so no real home directory is ever touched.

use std::path::PathBuf;

use seele_setup::{install, InstallOptions, Outcome};
use serde_json::Value;
use tempfile::TempDir;

fn opts_for(home: &TempDir) -> InstallOptions {
    InstallOptions {
        dry_run: false,
        backup: true,
        home_override: Some(home.path().to_path_buf()),
        seele_binary: Some(PathBuf::from("/usr/local/bin/seele")),
    }
}

fn read_json(path: &std::path::Path) -> Value {
    let raw = std::fs::read_to_string(path).expect("read config");
    serde_json::from_str(&raw).expect("parse json")
}

// -------- claude-code --------

#[test]
fn claude_code_creates_new_config_if_absent() {
    let home = TempDir::new().unwrap();
    let report = install("claude-code", &opts_for(&home)).unwrap();

    assert_eq!(report.outcome, Outcome::Created);
    assert_eq!(report.agent, "claude-code");
    assert_eq!(report.config_path, home.path().join(".claude.json"));

    let v = read_json(&report.config_path);
    assert_eq!(v["mcpServers"]["seele"]["command"], "/usr/local/bin/seele");
    assert_eq!(v["mcpServers"]["seele"]["args"], serde_json::json!(["mcp"]));
}

#[test]
fn claude_code_adds_to_existing_config_without_clobbering() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".claude.json");
    // Existing config with another mcpServer + an unrelated top-level key.
    std::fs::write(
        &path,
        r#"{
          "mcpServers": {
            "other-tool": {"command": "other", "args": []}
          },
          "user_settings": {"theme": "dark"}
        }"#,
    )
    .unwrap();

    let report = install("claude-code", &opts_for(&home)).unwrap();
    assert_eq!(report.outcome, Outcome::Added);

    let v = read_json(&path);
    assert!(v["mcpServers"]["other-tool"]["command"] == "other");
    assert!(v["mcpServers"]["seele"]["command"] == "/usr/local/bin/seele");
    assert_eq!(v["user_settings"]["theme"], "dark");
}

#[test]
fn claude_code_re_running_is_idempotent_unchanged() {
    let home = TempDir::new().unwrap();
    let first = install("claude-code", &opts_for(&home)).unwrap();
    assert_eq!(first.outcome, Outcome::Created);
    let second = install("claude-code", &opts_for(&home)).unwrap();
    assert_eq!(second.outcome, Outcome::Unchanged);
    assert!(
        second.backup_path.is_none(),
        "unchanged should not produce a backup"
    );
}

#[test]
fn claude_code_updates_when_seele_entry_differs() {
    let home = TempDir::new().unwrap();
    // Pre-existing seele entry with a stale binary path.
    let path = home.path().join(".claude.json");
    std::fs::write(
        &path,
        r#"{"mcpServers":{"seele":{"command":"/old/seele","args":["mcp"]}}}"#,
    )
    .unwrap();

    let report = install("claude-code", &opts_for(&home)).unwrap();
    assert_eq!(report.outcome, Outcome::Updated);
    assert!(report.backup_path.is_some(), "update should back up");

    let v = read_json(&path);
    assert_eq!(v["mcpServers"]["seele"]["command"], "/usr/local/bin/seele");
}

#[test]
fn claude_code_dry_run_does_not_touch_disk() {
    let home = TempDir::new().unwrap();
    let mut opts = opts_for(&home);
    opts.dry_run = true;

    let report = install("claude-code", &opts).unwrap();
    assert_eq!(report.outcome, Outcome::DryRun);
    assert!(report.preview.is_some());
    assert!(!report.config_path.exists());
}

// -------- cursor --------

#[test]
fn cursor_writes_to_cursor_mcp_json() {
    let home = TempDir::new().unwrap();
    let report = install("cursor", &opts_for(&home)).unwrap();
    assert_eq!(
        report.config_path,
        home.path().join(".cursor").join("mcp.json")
    );
    assert!(report.config_path.exists());
    let v = read_json(&report.config_path);
    assert_eq!(v["mcpServers"]["seele"]["command"], "/usr/local/bin/seele");
}

// -------- windsurf --------

#[test]
fn windsurf_writes_to_codeium_windsurf_mcp_config_json() {
    let home = TempDir::new().unwrap();
    let report = install("windsurf", &opts_for(&home)).unwrap();
    let expected = home
        .path()
        .join(".codeium")
        .join("windsurf")
        .join("mcp_config.json");
    assert_eq!(report.config_path, expected);
    assert!(expected.exists());
}

// -------- kimi-code --------

#[test]
fn kimi_code_creates_new_config_if_absent() {
    let home = TempDir::new().unwrap();
    let report = install("kimi-code", &opts_for(&home)).unwrap();

    assert_eq!(report.outcome, Outcome::Created);
    assert_eq!(report.agent, "kimi-code");
    assert_eq!(
        report.config_path,
        home.path().join(".kimi-code").join("mcp.json")
    );

    let v = read_json(&report.config_path);
    assert_eq!(v["mcpServers"]["seele"]["command"], "/usr/local/bin/seele");
    assert_eq!(v["mcpServers"]["seele"]["args"], serde_json::json!(["mcp"]));
}

#[test]
fn kimi_code_re_running_is_idempotent_unchanged() {
    let home = TempDir::new().unwrap();
    let first = install("kimi-code", &opts_for(&home)).unwrap();
    assert_eq!(first.outcome, Outcome::Created);
    let second = install("kimi-code", &opts_for(&home)).unwrap();
    assert_eq!(second.outcome, Outcome::Unchanged);
    assert!(
        second.backup_path.is_none(),
        "unchanged should not produce a backup"
    );
}

#[test]
fn kimi_code_is_listed_as_implemented() {
    // `seele setup --list` tags agents from `implemented_agent_names()`
    // as "implemented"; the rest as "skeleton (v0.2)".
    let implemented = seele_setup::implemented_agent_names();
    assert!(
        implemented.contains(&"kimi-code"),
        "kimi-code missing from implemented list: {implemented:?}"
    );
    let all = seele_setup::all_agent_names();
    assert!(
        all.contains(&"kimi-code"),
        "kimi-code missing from known agents: {all:?}"
    );
}

// -------- antigravity --------

#[test]
fn antigravity_creates_new_config_if_absent() {
    let home = TempDir::new().unwrap();
    let report = install("antigravity", &opts_for(&home)).unwrap();

    assert_eq!(report.outcome, Outcome::Created);
    assert_eq!(report.agent, "antigravity");
    assert_eq!(
        report.config_path,
        home.path()
            .join(".gemini")
            .join("config")
            .join("mcp_config.json")
    );

    let v = read_json(&report.config_path);
    assert_eq!(v["mcpServers"]["seele"]["command"], "/usr/local/bin/seele");
    assert_eq!(v["mcpServers"]["seele"]["args"], serde_json::json!(["mcp"]));
}

// -------- codex --------

#[test]
fn codex_creates_toml_in_test_home_with_spaced_binary_path() {
    let home = TempDir::new().unwrap();
    let mut opts = opts_for(&home);
    opts.seele_binary = Some(PathBuf::from(r"C:\Program Files\SEELE\seele.exe"));
    let report = install("codex", &opts).unwrap();
    assert_eq!(report.outcome, Outcome::Created);
    assert_eq!(report.config_path, home.path().join(".codex/config.toml"));
    let raw = std::fs::read_to_string(&report.config_path).unwrap();
    let doc = raw.parse::<toml_edit::DocumentMut>().unwrap();
    assert_eq!(
        doc["mcp_servers"]["seele"]["command"].as_str(),
        Some(r"C:\Program Files\SEELE\seele.exe")
    );
    assert_eq!(
        doc["mcp_servers"]["seele"]["args"]
            .as_array()
            .unwrap()
            .get(0)
            .unwrap()
            .as_str(),
        Some("mcp")
    );
}

#[test]
fn codex_preserves_other_servers_comments_crlf_and_custom_seele_options() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".codex/config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let before = "# personal settings\r\nmodel = \"gpt-6\"\r\n\r\n[mcp_servers.other]\r\ncommand = \"other\" # keep me\r\n\r\n[mcp_servers.other.env]\r\nTOKEN = \"secret-value\"\r\n\r\n[mcp_servers.seele]\r\ncommand = \"old-seele\" # keep target comment\r\nargs = [\"mcp\", \"--db\", \"C:\\\\db path\\\\seele.db\"]\r\nenabled = false\r\n\r\n[mcp_servers.seele.env]\r\nSEELE_TOKEN = \"secret-too\"\r\n";
    std::fs::write(&path, before).unwrap();
    let first = install("codex", &opts_for(&home)).unwrap();
    assert_eq!(first.outcome, Outcome::Updated);
    let backup = first.backup_path.unwrap();
    assert_eq!(std::fs::read_to_string(backup).unwrap(), before);
    let after = std::fs::read_to_string(&path).unwrap();
    assert!(after.contains("# personal settings\r\n"));
    assert!(after.contains("command = \"other\" # keep me\r\n"));
    assert!(after.contains("# keep target comment\r\n"));
    assert!(after.contains("TOKEN = \"secret-value\"\r\n"));
    assert!(after.contains("SEELE_TOKEN = \"secret-too\"\r\n"));
    assert!(
        !after.replace("\r\n", "").contains('\n'),
        "must keep CRLF line endings"
    );
    let doc = after.parse::<toml_edit::DocumentMut>().unwrap();
    assert_eq!(
        doc["mcp_servers"]["seele"]["command"].as_str(),
        Some("/usr/local/bin/seele")
    );
    assert_eq!(
        doc["mcp_servers"]["seele"]["args"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        doc["mcp_servers"]["seele"]["enabled"].as_bool(),
        Some(false)
    );
    let second = install("codex", &opts_for(&home)).unwrap();
    assert_eq!(second.outcome, Outcome::Unchanged);
    assert!(second.backup_path.is_none());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), after);
}

#[test]
fn codex_adds_to_inline_mcp_servers_without_losing_existing_entry() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".codex/config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        "mcp_servers = { other = { command = 'other', args = [] } } # inline\n",
    )
    .unwrap();
    let report = install("codex", &opts_for(&home)).unwrap();
    assert_eq!(report.outcome, Outcome::Added);
    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(raw.contains("# inline"));
    let doc = raw.parse::<toml_edit::DocumentMut>().unwrap();
    assert_eq!(
        doc["mcp_servers"]["other"]["command"].as_str(),
        Some("other")
    );
    assert_eq!(
        doc["mcp_servers"]["seele"]["command"].as_str(),
        Some("/usr/local/bin/seele")
    );
}

#[test]
fn codex_keeps_existing_binary_and_global_flags_without_explicit_override() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".codex/config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let raw = "[mcp_servers.seele]\ncommand = 'C:\\Program Files\\SEELE\\seele.exe'\nargs = ['--db', 'C:\\data path\\seele.db', 'mcp']\nenabled = true\n";
    std::fs::write(&path, raw).unwrap();
    let mut opts = opts_for(&home);
    opts.seele_binary = None;
    let report = install("codex", &opts).unwrap();
    assert_eq!(report.outcome, Outcome::Unchanged);
    assert!(report.backup_path.is_none());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), raw);
}

#[test]
fn codex_rejects_malformed_or_incompatible_config_without_touching_it() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".codex/config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    for raw in [
        "model = [",
        "mcp_servers = 2\n",
        "[mcp_servers.seele]\nurl = 'https://example.test/mcp'\n",
        "[mcp_servers.seele]\nargs = ['serve']\n",
    ] {
        std::fs::write(&path, raw).unwrap();
        let err = install("codex", &opts_for(&home)).unwrap_err();
        assert!(err.to_string().contains("invalid existing config"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), raw);
    }
    let secret = "TOKEN_SECRET = 'private'\n[broken\n";
    std::fs::write(&path, secret).unwrap();
    let err = install("codex", &opts_for(&home)).unwrap_err();
    assert!(!err.to_string().contains("TOKEN_SECRET"));
    assert!(!err.to_string().contains("private"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), secret);
}

#[test]
fn codex_dry_run_does_not_expose_unrelated_secret_or_write() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".codex/config.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let raw = "[mcp_servers.other.env]\nTOKEN = 'private-value'\n";
    std::fs::write(&path, raw).unwrap();
    let mut opts = opts_for(&home);
    opts.dry_run = true;
    let report = install("codex", &opts).unwrap();
    assert_eq!(report.outcome, Outcome::DryRun);
    assert!(!report.preview.unwrap().contains("private-value"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), raw);
    assert!(report.backup_path.is_none());
}

// -------- skeleton agents --------

#[test]
fn skeleton_agents_return_not_implemented() {
    let home = TempDir::new().unwrap();
    for name in ["opencode", "aider", "cody", "continue", "zed"] {
        let err = install(name, &opts_for(&home)).unwrap_err();
        let s = err.to_string();
        assert!(
            s.contains("not implemented in v0.1"),
            "expected NotImplemented, got: {s}"
        );
    }
}

#[test]
fn unknown_agent_returns_unknown_agent_error() {
    let home = TempDir::new().unwrap();
    let err = install("notreal", &opts_for(&home)).unwrap_err();
    assert!(err.to_string().contains("unknown agent"));
}

// -------- error cases --------

#[test]
fn invalid_existing_config_errors_loudly_without_clobbering() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".claude.json");
    std::fs::write(&path, "not even json {{{").unwrap();
    let err = install("claude-code", &opts_for(&home)).unwrap_err();
    let s = err.to_string();
    assert!(
        s.contains("invalid existing config"),
        "expected InvalidExistingConfig, got: {s}"
    );
    // File is still untouched.
    let raw = std::fs::read_to_string(&path).unwrap();
    assert_eq!(raw, "not even json {{{");
}

#[test]
fn invalid_existing_config_non_object_root_errors() {
    let home = TempDir::new().unwrap();
    let path = home.path().join(".claude.json");
    std::fs::write(&path, "[1, 2, 3]").unwrap();
    let err = install("claude-code", &opts_for(&home)).unwrap_err();
    assert!(err.to_string().contains("root is not an object"));
}

// -------- listing --------

#[test]
fn all_agent_names_includes_implemented_and_skeleton() {
    let names = seele_setup::all_agent_names();
    for expected in [
        "claude-code",
        "cursor",
        "windsurf",
        "kimi-code",
        "antigravity",
        "codex",
        "opencode",
        "aider",
        "cody",
        "continue",
        "zed",
    ] {
        assert!(names.contains(&expected), "missing {expected} from list");
    }
}

#[test]
fn setup_all_installs_six_agents_only_in_test_home() {
    let home = TempDir::new().unwrap();
    let implemented = seele_setup::implemented_agent_names();
    assert_eq!(
        implemented,
        vec![
            "claude-code",
            "cursor",
            "windsurf",
            "kimi-code",
            "antigravity",
            "codex"
        ]
    );
    for name in implemented {
        let report = install(name, &opts_for(&home)).unwrap();
        assert_eq!(report.outcome, Outcome::Created, "{name}");
        assert!(report.config_path.starts_with(home.path()), "{name}");
    }
    let antigravity = read_json(&home.path().join(".gemini/config/mcp_config.json"));
    assert_eq!(
        antigravity["mcpServers"]["seele"]["args"],
        serde_json::json!(["mcp"])
    );
    let kimi = read_json(&home.path().join(".kimi-code/mcp.json"));
    assert_eq!(
        kimi["mcpServers"]["seele"]["args"],
        serde_json::json!(["mcp"])
    );
}

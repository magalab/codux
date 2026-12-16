use super::*;

#[cfg(not(windows))]
#[test]
fn claude_wrapper_applies_driver_memory_prompt_injection() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let dir = std::env::temp_dir().join(format!("codux-claude-wrapper-memory-{}", Uuid::new_v4()));
    let bridge = AIRuntimeBridge::with_paths(dir.join("root"), dir.join("temp"), dir.join("home"));
    bridge.stage_assets().unwrap();

    let real_bin = dir.join("real-bin");
    fs::create_dir_all(&real_bin).unwrap();
    let fake_claude = real_bin.join("claude");
    fs::write(&fake_claude, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").unwrap();
    let mut permissions = fs::metadata(&fake_claude).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&fake_claude, permissions).unwrap();

    let prompt_file = dir.join("memory-prompt.txt");
    fs::write(&prompt_file, "Use Claude memory.").unwrap();

    let search_path = format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", real_bin.display());
    let output = Command::new(bridge.wrapper_bin_dir().join("claude"))
        .env("PATH", &search_path)
        .env("DMUX_ORIGINAL_PATH", &search_path)
        .env("DMUX_SESSION_ID", "terminal-1")
        .env("DMUX_RUNTIME_EVENT_DIR", dir.join("events"))
        .env("DMUX_AI_MEMORY_PROMPT_FILE", &prompt_file)
        .env_remove("DMUX_ACTIVE_AI_RESOLVED_PATH")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "wrapper should execute fake claude, stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let args = String::from_utf8_lossy(&output.stdout);
    assert!(args.lines().any(|arg| arg == "--append-system-prompt"));
    assert!(args.lines().any(|arg| arg == "Use Claude memory."));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(not(windows))]
#[test]
fn claude_wrapper_passthroughs_login_without_runtime_injection() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let dir = std::env::temp_dir().join(format!("codux-claude-wrapper-login-{}", Uuid::new_v4()));
    let bridge = AIRuntimeBridge::with_paths(dir.join("root"), dir.join("temp"), dir.join("home"));
    bridge.stage_assets().unwrap();

    let real_bin = dir.join("real-bin");
    fs::create_dir_all(&real_bin).unwrap();
    let fake_claude = real_bin.join("claude");
    fs::write(&fake_claude, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").unwrap();
    let mut permissions = fs::metadata(&fake_claude).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&fake_claude, permissions).unwrap();

    let permissions_file = dir.join("tool-permissions.json");
    fs::write(
        &permissions_file,
        serde_json::json!({
            "claudeCode": "fullAccess",
            "claudeCodeModel": "claude-sonnet"
        })
        .to_string(),
    )
    .unwrap();
    let prompt_file = dir.join("memory-prompt.txt");
    fs::write(&prompt_file, "Use Claude memory.").unwrap();
    let binding_dir = dir.join("bindings");

    let search_path = format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", real_bin.display());
    let output = Command::new(bridge.wrapper_bin_dir().join("claude"))
        .arg("login")
        .env("PATH", &search_path)
        .env("DMUX_ORIGINAL_PATH", &search_path)
        .env("DMUX_SESSION_ID", "terminal-1")
        .env("DMUX_PROJECT_ID", "project-1")
        .env("DMUX_RUNTIME_EVENT_DIR", dir.join("events"))
        .env("DMUX_AI_RUNTIME_BINDING_DIR", &binding_dir)
        .env("DMUX_TOOL_PERMISSION_SETTINGS_FILE", &permissions_file)
        .env("DMUX_AI_MEMORY_PROMPT_FILE", &prompt_file)
        .env_remove("DMUX_EXTERNAL_SESSION_ID")
        .env_remove("DMUX_ACTIVE_AI_RESOLVED_PATH")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "wrapper should execute fake claude, stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let args = String::from_utf8_lossy(&output.stdout);
    assert_eq!(args.lines().collect::<Vec<_>>(), vec!["login"]);
    assert!(!binding_dir.join("terminal-1-claude.json").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(not(windows))]
#[test]
fn claude_wrapper_keeps_runtime_injection_for_resume() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    let dir =
        std::env::temp_dir().join(format!("codux-claude-wrapper-resume-{}", Uuid::new_v4()));
    let bridge = AIRuntimeBridge::with_paths(dir.join("root"), dir.join("temp"), dir.join("home"));
    bridge.stage_assets().unwrap();

    let real_bin = dir.join("real-bin");
    fs::create_dir_all(&real_bin).unwrap();
    let fake_claude = real_bin.join("claude");
    fs::write(
        &fake_claude,
        "#!/bin/sh\nprintf 'external=%s\\n' \"$DMUX_EXTERNAL_SESSION_ID\"\nprintf 'model=%s\\n' \"$DMUX_ACTIVE_AI_MODEL\"\nprintf '%s\\n' \"$@\"\n",
    )
    .unwrap();
    let mut permissions = fs::metadata(&fake_claude).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&fake_claude, permissions).unwrap();

    let permissions_file = dir.join("tool-permissions.json");
    fs::write(
        &permissions_file,
        serde_json::json!({
            "claudeCode": "fullAccess",
            "claudeCodeModel": "claude-sonnet"
        })
        .to_string(),
    )
    .unwrap();
    let prompt_file = dir.join("memory-prompt.txt");
    fs::write(&prompt_file, "Use Claude memory.").unwrap();
    let binding_dir = dir.join("bindings");

    let search_path = format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", real_bin.display());
    let output = Command::new(bridge.wrapper_bin_dir().join("claude"))
        .args(["--resume", "session-1"])
        .env("PATH", &search_path)
        .env("DMUX_ORIGINAL_PATH", &search_path)
        .env("DMUX_SESSION_ID", "terminal-1")
        .env("DMUX_SESSION_INSTANCE_ID", "instance-1")
        .env("DMUX_PROJECT_ID", "project-1")
        .env("DMUX_PROJECT_NAME", "Project")
        .env("DMUX_PROJECT_PATH", dir.join("project"))
        .env("DMUX_SESSION_TITLE", "Claude")
        .env("DMUX_RUNTIME_EVENT_DIR", dir.join("events"))
        .env("DMUX_AI_RUNTIME_BINDING_DIR", &binding_dir)
        .env("DMUX_TOOL_PERMISSION_SETTINGS_FILE", &permissions_file)
        .env("DMUX_AI_MEMORY_PROMPT_FILE", &prompt_file)
        .env_remove("DMUX_ACTIVE_AI_RESOLVED_PATH")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "wrapper should execute fake claude, stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let args = String::from_utf8_lossy(&output.stdout);
    assert!(
        args.lines().any(|arg| arg == "model=claude-sonnet"),
        "{args}"
    );
    assert!(args.lines().any(|arg| arg == "--model"), "{args}");
    assert!(args.lines().any(|arg| arg == "claude-sonnet"), "{args}");
    assert!(
        args.lines()
            .any(|arg| arg == "--dangerously-skip-permissions"),
        "{args}"
    );
    assert!(
        args.lines().any(|arg| arg == "--append-system-prompt"),
        "{args}"
    );
    assert!(
        args.lines().any(|arg| arg == "Use Claude memory."),
        "{args}"
    );
    assert!(args.lines().any(|arg| arg == "--resume"), "{args}");
    assert!(args.lines().any(|arg| arg == "session-1"), "{args}");
    assert!(!args.lines().any(|arg| arg == "--session-id"), "{args}");

    let binding: serde_json::Value =
        serde_json::from_slice(&fs::read(binding_dir.join("terminal-1-claude.json")).unwrap())
            .unwrap();
    assert_eq!(binding["externalSessionId"].as_str(), Some("session-1"));
    assert_eq!(binding["sessionOrigin"].as_str(), Some("restored"));
    assert_eq!(binding["model"].as_str(), Some("claude-sonnet"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bridge_prepare_strips_codux_hooks_and_keeps_user_hooks() {
    let dir = std::env::temp_dir().join(format!("codux-ai-bridge-file-{}", Uuid::new_v4()));
    let home = dir.join("home");
    let claude_settings = home.join(".claude").join("settings.json");
    fs::create_dir_all(claude_settings.parent().unwrap()).unwrap();
    fs::write(
        &claude_settings,
        serde_json::json!({
            "env": { "ANTHROPIC_AUTH_TOKEN": "PROXY_MANAGED" },
            "includeCoAuthoredBy": false,
            "hooks": {
                "UserPromptSubmit": [{
                    "matcher": "",
                    "hooks": [
                        {
                            "type": "command",
                            "command": "'/old/dmux-ai-state.sh' 'prompt-submit' 'codux' 'claude'"
                        },
                        { "type": "command", "command": "echo user-hook" }
                    ]
                }]
            }
        })
        .to_string(),
    )
    .unwrap();
    // The runtime is non-intrusive: prepare() STRIPS codux hooks, never installs.
    let bridge = AIRuntimeBridge::with_paths(dir.join("root"), dir.join("temp"), home);

    bridge.prepare().unwrap();

    let settings: serde_json::Value =
        serde_json::from_slice(&fs::read(&claude_settings).unwrap()).unwrap();
    // The user's own settings and hook survive; only codux's entry is gone.
    assert_eq!(
        settings["env"]["ANTHROPIC_AUTH_TOKEN"].as_str(),
        Some("PROXY_MANAGED")
    );
    assert_eq!(settings["includeCoAuthoredBy"].as_bool(), Some(false));
    let serialized = settings.to_string();
    assert!(!serialized.contains("dmux-ai-state.sh"));
    assert!(serialized.contains("echo user-hook"));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(not(windows))]
#[test]
fn codewhale_hook_writes_runtime_event() {
    use std::process::{Command, Stdio};

    let dir = std::env::temp_dir().join(format!("codux-codewhale-event-{}", Uuid::new_v4()));
    let bridge = AIRuntimeBridge::with_paths(dir.join("root"), dir.join("temp"), dir.join("home"));
    bridge.stage_assets().unwrap();
    let events = dir.join("events");
    fs::create_dir_all(&events).unwrap();

    let mut child = Command::new(bridge.managed_hook_script())
        .args(["codewhale-message-submit", "codewhale"])
        .env("DMUX_SESSION_ID", "terminal-1")
        .env("DMUX_SESSION_INSTANCE_ID", "instance-1")
        .env("DMUX_PROJECT_ID", "project-1")
        .env("DMUX_PROJECT_NAME", "Project")
        .env("DMUX_PROJECT_PATH", "/tmp/project")
        .env("DMUX_SESSION_TITLE", "CodeWhale")
        .env("DMUX_RUNTIME_EVENT_DIR", &events)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let stdin = child.stdin.as_mut().unwrap();
        stdin
            .write_all(
                br#"{"event":"message_submit","session_id":"cw-session-1","workspace":"/tmp/project","text":"hello"}"#,
            )
            .unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "hook failed stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let mut entries = fs::read_dir(&events)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    entries.sort();
    assert_eq!(entries.len(), 1);
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&entries[0]).unwrap()).unwrap();
    assert_eq!(value["kind"], "ai-hook");
    assert_eq!(value["payload"]["kind"], "promptSubmitted");
    assert_eq!(value["payload"]["tool"], "codewhale");
    assert_eq!(value["payload"]["aiSessionID"], "cw-session-1");
    assert_eq!(value["payload"]["metadata"]["source"], "user-input");
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(not(windows))]
#[test]
fn codewhale_hook_without_payload_does_not_block() {
    use std::process::{Command, Stdio};

    let dir = std::env::temp_dir().join(format!("codux-codewhale-empty-{}", Uuid::new_v4()));
    let bridge = AIRuntimeBridge::with_paths(dir.join("root"), dir.join("temp"), dir.join("home"));
    bridge.stage_assets().unwrap();
    let events = dir.join("events");
    fs::create_dir_all(&events).unwrap();

    let output = Command::new(bridge.managed_hook_script())
        .args(["codewhale-message-submit", "codewhale"])
        .env("DMUX_SESSION_ID", "terminal-1")
        .env("DMUX_SESSION_INSTANCE_ID", "instance-1")
        .env("DMUX_PROJECT_ID", "project-1")
        .env("DMUX_PROJECT_NAME", "Project")
        .env("DMUX_PROJECT_PATH", "/tmp/project")
        .env("DMUX_SESSION_TITLE", "CodeWhale")
        .env("DMUX_RUNTIME_EVENT_DIR", &events)
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "hook failed stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut entries = fs::read_dir(&events)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    entries.sort();
    assert_eq!(entries.len(), 1);
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&entries[0]).unwrap()).unwrap();
    assert_eq!(value["payload"]["kind"], "promptSubmitted");
    assert_eq!(value["payload"]["tool"], "codewhale");
    assert_eq!(value["payload"]["aiSessionID"], serde_json::Value::Null);
    assert_eq!(value["payload"]["metadata"]["source"], "user-input");
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(not(windows))]
#[test]
fn codewhale_turn_end_hook_writes_interrupted_lifecycle_event() {
    use std::process::{Command, Stdio};

    let dir = std::env::temp_dir().join(format!("codux-codewhale-turn-end-{}", Uuid::new_v4()));
    let bridge = AIRuntimeBridge::with_paths(dir.join("root"), dir.join("temp"), dir.join("home"));
    bridge.stage_assets().unwrap();
    let events = dir.join("events");
    fs::create_dir_all(&events).unwrap();

    let mut child = Command::new(bridge.managed_hook_script())
        .args(["codewhale-turn-end", "codewhale"])
        .env("DMUX_SESSION_ID", "terminal-1")
        .env("DMUX_SESSION_INSTANCE_ID", "instance-1")
        .env("DMUX_PROJECT_ID", "project-1")
        .env("DMUX_PROJECT_NAME", "Project")
        .env("DMUX_PROJECT_PATH", "/tmp/project")
        .env("DMUX_SESSION_TITLE", "CodeWhale")
        .env("DMUX_ACTIVE_AI_MODEL", "deepseek-chat")
        .env("DMUX_RUNTIME_EVENT_DIR", &events)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let stdin = child.stdin.as_mut().unwrap();
        stdin
            .write_all(
                br#"{"event":"turn_end","session_id":"cw-session-1","status":"interrupted","totals":{"session_tokens":42}}"#,
            )
            .unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "hook failed stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );

    let mut entries = fs::read_dir(&events)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    entries.sort();
    assert_eq!(entries.len(), 1);
    let value = fs::read(&entries[0]).unwrap();
    let envelope: serde_json::Value = serde_json::from_slice(&value).unwrap();
    assert_eq!(envelope["kind"], "ai-lifecycle-hook");
    let hook = crate::ai_runtime::frame::runtime_frame_to_hook(&value).expect("hook");
    assert_eq!(hook.kind, "turnCompleted");
    assert_eq!(hook.tool, "codewhale");
    assert_eq!(hook.ai_session_id.as_deref(), Some("cw-session-1"));
    assert_eq!(hook.total_tokens, Some(42));
    let metadata = hook.metadata.expect("metadata");
    assert_eq!(metadata.was_interrupted, Some(true));
    assert_eq!(metadata.has_completed_turn, Some(false));
    fs::remove_dir_all(dir).unwrap();
}

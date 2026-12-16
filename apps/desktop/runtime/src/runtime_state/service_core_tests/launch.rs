#[test]
fn launch_artifacts_include_tool_context_when_memory_is_disabled() {
    let support_dir = std::env::temp_dir().join(format!(
        "codux-runtime-tool-context-{}",
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&support_dir).unwrap();
    fs::write(
        support_dir.join("settings.json"),
        serde_json::json!({
            "ai": {
                "globalPrompt": "",
                "memory": {
                    "enabled": false,
                    "automaticInjectionEnabled": false
                }
            }
        })
        .to_string(),
    )
    .unwrap();

    let service = RuntimeService::new(support_dir.clone());
    let workspace_id = format!("project-a-{}", uuid::Uuid::new_v4());
    let artifacts = service
        .prepare_workspace_memory_launch_artifacts(
            "project-a",
            &workspace_id,
            "Project A",
            "/workspace/project-a",
        )
        .expect("tool launch context should create artifacts");
    let agents = fs::read_to_string(artifacts.workspace_root.join("AGENTS.md")).unwrap();

    assert!(agents.starts_with("# Codux Environment Directive"));
    assert!(agents.contains("codux-worktree create"));
    assert!(agents.contains("waits for the child agent to complete"));
    assert!(!agents.contains("codux-ssh"));
    assert!(!agents.contains("codux-db"));
    assert!(!agents.contains("project active entry"));

    fs::remove_dir_all(support_dir).ok();
    fs::remove_dir_all(artifacts.workspace_root).ok();
}

#[test]
fn launch_artifacts_include_environment_directive_without_profiles() {
    let support_dir = std::env::temp_dir().join(format!(
        "codux-runtime-environment-directive-{}",
        uuid::Uuid::new_v4()
    ));
    fs::create_dir_all(&support_dir).unwrap();
    fs::write(
        support_dir.join("settings.json"),
        serde_json::json!({
            "ai": {
                "globalPrompt": "",
                "memory": {
                    "enabled": false,
                    "automaticInjectionEnabled": false
                }
            }
        })
        .to_string(),
    )
    .unwrap();

    let service = RuntimeService::new(support_dir.clone());
    let workspace_id = format!("project-a-{}", uuid::Uuid::new_v4());
    let artifacts = service
        .prepare_workspace_memory_launch_artifacts(
            "project-a",
            &workspace_id,
            "Project A",
            "/workspace/project-a",
        )
        .expect("environment directive should create artifacts");
    let agents = fs::read_to_string(artifacts.workspace_root.join("AGENTS.md")).unwrap();

    assert!(agents.starts_with("# Codux Environment Directive"));
    assert!(agents.contains("codux-worktree create"));
    assert!(agents.contains("# Codux Memory"));
    assert!(!agents.contains("project active entry"));

    fs::remove_dir_all(support_dir).ok();
    fs::remove_dir_all(artifacts.workspace_root).ok();
}

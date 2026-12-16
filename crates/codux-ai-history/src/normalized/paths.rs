fn claude_project_log_paths(project_path: &str, home: &Path) -> Vec<PathBuf> {
    let directory_name = project_path.replace(['/', '.'], "-");
    directory_files(
        &home.join(".claude").join("projects").join(directory_name),
        "jsonl",
    )
}

fn agy_session_paths(project_path: &str, home: &Path) -> Vec<PathBuf> {
    let root_dir = home.join(".gemini").join("antigravity-cli");
    let mut files = Vec::new();
    files.extend(
        directory_files(&root_dir.join("conversations"), "db")
            .into_iter()
            .filter(|path| agy_db_belongs_to_project(path, project_path)),
    );
    files.sort_by_key(|path| std::cmp::Reverse(file_modified_millis(path).unwrap_or(0)));
    files
}

fn agy_db_belongs_to_project(path: &Path, project_path: &str) -> bool {
    crate::agy_db::parse_agy_conversation_db(path)
        .and_then(|conversation| conversation.project_path)
        .map(|path| paths_equivalent(Some(&path), project_path))
        .unwrap_or(false)
}

fn codex_session_paths(project_path: &str, home: &Path) -> Vec<PathBuf> {
    let database_path = home.join(".codex").join("state_5.sqlite");
    let from_database = codex_session_paths_from_database(project_path, &database_path);
    if !from_database.is_empty() {
        return from_database;
    }
    recursive_files(&home.join(".codex").join("sessions"), "jsonl")
        .into_iter()
        .filter(|path| codex_rollout_file_belongs_to_project(path, project_path))
        .collect()
}

fn codex_session_paths_from_database(project_path: &str, database_path: &Path) -> Vec<PathBuf> {
    if !database_path.exists() {
        return Vec::new();
    }
    let Ok(conn) = Connection::open(database_path) else {
        return Vec::new();
    };
    let Ok(mut statement) = conn.prepare(
        r#"
        SELECT rollout_path, cwd
        FROM threads
        WHERE rollout_path IS NOT NULL
        ORDER BY updated_at DESC;
        "#,
    ) else {
        return Vec::new();
    };
    let Ok(rows) = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
    }) else {
        return Vec::new();
    };

    let mut files = Vec::new();
    let mut seen = HashMap::<String, bool>::new();
    for row in rows.flatten() {
        let (rollout_path, cwd) = row;
        if !paths_equivalent(cwd.as_deref(), project_path) {
            continue;
        }
        if rollout_path.trim().is_empty() || seen.insert(rollout_path.clone(), true).is_some() {
            continue;
        }
        let file_path = PathBuf::from(rollout_path);
        if file_path.exists() {
            files.push(file_path);
        }
    }
    files
}

fn codex_rollout_file_belongs_to_project(file_path: &Path, project_path: &str) -> bool {
    let mut line_count = 0usize;
    let mut matches_project = false;
    let _ = for_each_jsonl_line(file_path, 0, |line, _| {
        line_count += 1;
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            return line_count < 20;
        };
        let row_type = row.get("type").and_then(|value| value.as_str());
        let payload = row.get("payload").unwrap_or(&Value::Null);
        if matches!(row_type, Some("session_meta") | Some("turn_context"))
            && let Some(cwd) = payload.get("cwd").and_then(|value| value.as_str())
        {
            matches_project = paths_equivalent(Some(cwd), project_path);
            return false;
        }
        line_count < 20
    });
    matches_project
}

fn opencode_history_source_paths(home: &Path) -> Vec<PathBuf> {
    let database_path = home
        .join(".local")
        .join("share")
        .join("opencode")
        .join("opencode.db");
    if database_path.exists() {
        return vec![database_path];
    }
    opencode_legacy_message_paths(home)
}

fn opencode_legacy_message_paths(home: &Path) -> Vec<PathBuf> {
    let messages_dir = home
        .join(".local")
        .join("share")
        .join("opencode")
        .join("storage")
        .join("message");
    let Ok(entries) = fs::read_dir(messages_dir) else {
        return Vec::new();
    };
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir()
            || !dir
                .file_name()
                .and_then(|value| value.to_str())
                .map(|value| value.starts_with("ses_"))
                .unwrap_or(false)
        {
            continue;
        }
        files.extend(directory_files(&dir, "json"));
    }
    files.sort();
    files
}

fn parse_agy_history_file(project: &AIHistoryProjectRequest, file_path: &Path) -> ParsedHistory {
    if file_path.extension().and_then(|value| value.to_str()) != Some("db") {
        return ParsedHistory::default();
    }
    parse_agy_database_history_file(project, file_path)
}

fn parse_agy_database_history_file(
    project: &AIHistoryProjectRequest,
    file_path: &Path,
) -> ParsedHistory {
    let Some(conversation) = crate::agy_db::parse_agy_conversation_db(file_path) else {
        return ParsedHistory::default();
    };
    if !paths_equivalent(conversation.project_path.as_deref(), &project.path) {
        return ParsedHistory::default();
    }
    let session_id = conversation
        .conversation_id
        .clone()
        .unwrap_or_else(|| deterministic_uuid(&file_path.display().to_string()));
    let mut result = ParsedHistory::default();
    for event in &conversation.events {
        result.events.push(HistoryEvent {
            source: "agy".to_string(),
            session_id: session_id.clone(),
            timestamp: event.timestamp,
            kind: match event.role {
                crate::agy_db::AgyConversationRole::User => HistoryEventKind::Request,
                crate::agy_db::AgyConversationRole::Assistant => HistoryEventKind::Activity,
            },
        });
    }
    if conversation.has_token_usage() {
        result.entries.push(HistoryEntry {
            source: "agy".to_string(),
            session_id: session_id.clone(),
            external_session_id: Some(session_id),
            session_title: conversation.title.or_else(|| Some(project.name.clone())),
            timestamp: conversation
                .last_seen_at
                .or(conversation.last_model_at)
                .or(conversation.last_user_at)
                .unwrap_or(0.0),
            model: conversation.model,
            input_tokens: conversation.input_tokens,
            output_tokens: conversation.output_tokens,
            cached_input_tokens: conversation.cached_input_tokens,
            reasoning_output_tokens: conversation.reasoning_output_tokens,
            usage_amounts: Vec::new(),
        });
    }
    result
}

fn parse_opencode_history_file(
    project: &AIHistoryProjectRequest,
    file_path: &Path,
) -> ParsedHistory {
    parse_opencode_like_history_file("opencode", project, file_path)
}

fn parse_opencode_like_history_file(
    source: &str,
    project: &AIHistoryProjectRequest,
    file_path: &Path,
) -> ParsedHistory {
    if file_path.extension().and_then(|value| value.to_str()) == Some("db") {
        parse_opencode_database(source, project, file_path)
    } else {
        parse_opencode_legacy_message_file(source, project, file_path)
    }
}

fn parse_opencode_database(
    source: &str,
    project: &AIHistoryProjectRequest,
    file_path: &Path,
) -> ParsedHistory {
    parse_opencode_current_database(source, project, file_path)
        .or_else(|| parse_opencode_legacy_database(source, project, file_path))
        .unwrap_or_default()
}

fn parse_opencode_current_database(
    source: &str,
    project: &AIHistoryProjectRequest,
    file_path: &Path,
) -> Option<ParsedHistory> {
    let mut result = ParsedHistory::default();
    let Ok(conn) = Connection::open(file_path) else {
        return Some(result);
    };
    let Ok(mut statement) = conn.prepare(
        r#"
        SELECT id, title, directory, COALESCE(path, ''), time_created, time_updated,
               tokens_input, tokens_output, tokens_reasoning, tokens_cache_read, model
        FROM session
        WHERE time_archived IS NULL
        ORDER BY time_updated ASC, id ASC;
        "#,
    ) else {
        return None;
    };
    let Ok(rows) = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, i64>(5)?,
            row.get::<_, i64>(6)?,
            row.get::<_, i64>(7)?,
            row.get::<_, i64>(8)?,
            row.get::<_, i64>(9)?,
            row.get::<_, Option<String>>(10)?,
        ))
    }) else {
        return Some(result);
    };

    for row in rows.flatten() {
        let (
            session_id,
            title,
            directory,
            sub_path,
            session_created_at,
            session_updated_at,
            input_tokens,
            output_tokens,
            reasoning_output_tokens,
            cached_input_tokens,
            model,
        ) = row;
        if !opencode_session_matches_project(&directory, &sub_path, &project.path) {
            continue;
        }

        let parsed_messages = parse_opencode_current_messages(source, &conn, &session_id);
        result.events.extend(parsed_messages.events);

        let timestamp = parsed_messages
            .last_seen_at
            .max(opencode_epoch_value_seconds(session_updated_at))
            .max(opencode_epoch_value_seconds(session_created_at));
        let model = parsed_messages
            .last_model
            .or_else(|| model.as_deref().and_then(opencode_model_from_value));
        if input_tokens + output_tokens + reasoning_output_tokens > 0 || cached_input_tokens > 0 {
            result.entries.push(HistoryEntry {
                source: source.to_string(),
                session_id: session_id.clone(),
                external_session_id: Some(session_id),
                session_title: title
                    .as_deref()
                    .and_then(normalized_string)
                    .or_else(|| Some(project.name.clone())),
                timestamp,
                model,
                input_tokens: input_tokens.max(0),
                output_tokens: output_tokens.max(0),
                cached_input_tokens: cached_input_tokens.max(0),
                reasoning_output_tokens: reasoning_output_tokens.max(0),
                usage_amounts: Vec::new(),
            });
        }
    }
    Some(result)
}

#[derive(Default)]
struct OpenCodeCurrentMessages {
    events: Vec<HistoryEvent>,
    last_seen_at: f64,
    last_model: Option<String>,
}

fn parse_opencode_current_messages(
    source: &str,
    conn: &Connection,
    session_id: &str,
) -> OpenCodeCurrentMessages {
    let mut parsed = OpenCodeCurrentMessages::default();
    if parse_opencode_session_message_events(source, conn, session_id, &mut parsed) {
        return parsed;
    }
    parse_opencode_message_events(source, conn, session_id, &mut parsed);
    parsed
}

fn parse_opencode_session_message_events(
    source: &str,
    conn: &Connection,
    session_id: &str,
    parsed: &mut OpenCodeCurrentMessages,
) -> bool {
    let Ok(mut statement) = conn.prepare(
        r#"
        SELECT type, data, time_created, time_updated
        FROM session_message
        WHERE session_id = ?1
        ORDER BY seq ASC;
        "#,
    ) else {
        return false;
    };
    let Ok(rows) = statement.query_map([session_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
        ))
    }) else {
        return false;
    };

    let mut had_row = false;
    for row in rows.flatten() {
        let (message_type, data, created_at_raw, updated_at_raw) = row;
        had_row = true;
        let data = serde_json::from_str::<Value>(&data).unwrap_or(Value::Null);
        let created_at = opencode_epoch_value_seconds(created_at_raw);
        let updated_at = opencode_epoch_value_seconds(updated_at_raw);
        parsed.last_seen_at = parsed.last_seen_at.max(created_at).max(updated_at);
        if let Some(model) = opencode_message_model(&data) {
            parsed.last_model = Some(model);
        }
        let kind = match message_type.as_str() {
            "user" => Some(HistoryEventKind::Request),
            "assistant" => Some(HistoryEventKind::Activity),
            _ => None,
        };
        if let Some(kind) = kind {
            parsed.events.push(HistoryEvent {
                source: source.to_string(),
                session_id: session_id.to_string(),
                timestamp: created_at,
                kind,
            });
        }
    }
    had_row
}

fn parse_opencode_message_events(
    source: &str,
    conn: &Connection,
    session_id: &str,
    parsed: &mut OpenCodeCurrentMessages,
) {
    let Ok(mut statement) = conn.prepare(
        r#"
        SELECT id, data, time_created, time_updated
        FROM message
        WHERE session_id = ?1
        ORDER BY time_created ASC, id ASC;
        "#,
    ) else {
        return;
    };
    let Ok(rows) = statement.query_map([session_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
        ))
    }) else {
        return;
    };

    for row in rows.flatten() {
        let (message_id, data, created_at_raw, updated_at_raw) = row;
        let data = serde_json::from_str::<Value>(&data).unwrap_or(Value::Null);
        let created_at = opencode_epoch_value_seconds(created_at_raw);
        let updated_at = opencode_epoch_value_seconds(updated_at_raw);
        parsed.last_seen_at = parsed.last_seen_at.max(created_at).max(updated_at);
        if let Some(model) = opencode_message_model(&data) {
            parsed.last_model = Some(model);
        }
        let kind = match data.get("role").and_then(|value| value.as_str()) {
            Some("user") => Some(HistoryEventKind::Request),
            Some("assistant") => Some(HistoryEventKind::Activity),
            _ => None,
        };
        if let Some(kind) = kind {
            parsed.events.push(HistoryEvent {
                source: source.to_string(),
                session_id: session_id.to_string(),
                timestamp: created_at,
                kind,
            });
        }
        parse_opencode_part_models(conn, &message_id, parsed);
    }
}

fn parse_opencode_part_models(
    conn: &Connection,
    message_id: &str,
    parsed: &mut OpenCodeCurrentMessages,
) {
    let Ok(mut statement) = conn.prepare(
        r#"
        SELECT data, time_created, time_updated
        FROM part
        WHERE message_id = ?1
        ORDER BY time_created ASC, id ASC;
        "#,
    ) else {
        return;
    };
    let Ok(rows) = statement.query_map([message_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, i64>(2)?,
        ))
    }) else {
        return;
    };
    for row in rows.flatten() {
        let (data, created_at_raw, updated_at_raw) = row;
        let data = serde_json::from_str::<Value>(&data).unwrap_or(Value::Null);
        parsed.last_seen_at = parsed
            .last_seen_at
            .max(opencode_epoch_value_seconds(created_at_raw))
            .max(opencode_epoch_value_seconds(updated_at_raw));
        if let Some(model) = opencode_message_model(&data) {
            parsed.last_model = Some(model);
        }
    }
}

fn parse_opencode_legacy_database(
    source: &str,
    project: &AIHistoryProjectRequest,
    file_path: &Path,
) -> Option<ParsedHistory> {
    let mut result = ParsedHistory::default();
    let Ok(conn) = Connection::open(file_path) else {
        return Some(result);
    };
    let Ok(mut statement) = conn.prepare(
        r#"
        SELECT s.id, s.title, m.data
        FROM session s
        JOIN message m ON m.session_id = s.id
        WHERE s.time_archived IS NULL
        ORDER BY m.time_created ASC;
        "#,
    ) else {
        return None;
    };
    let Ok(rows) = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, String>(2)?,
        ))
    }) else {
        return Some(result);
    };

    for row in rows.flatten() {
        let (session_id, title, data) = row;
        let Ok(payload) = serde_json::from_str::<Value>(&data) else {
            continue;
        };
        let Some(root_path) = payload
            .get("path")
            .and_then(|value| value.get("root"))
            .and_then(|value| value.as_str())
        else {
            continue;
        };
        if !paths_equivalent(Some(root_path), &project.path) {
            continue;
        }
        let Some(timestamp) = payload
            .get("time")
            .and_then(|value| value.get("created"))
            .and_then(value_to_string)
            .and_then(|value| parse_opencode_timestamp(&value))
        else {
            continue;
        };
        let kind = if payload.get("role").and_then(|value| value.as_str()) == Some("user") {
            HistoryEventKind::Request
        } else {
            HistoryEventKind::Activity
        };
        result.events.push(HistoryEvent {
            source: source.to_string(),
            session_id: session_id.clone(),
            timestamp,
            kind,
        });
        let model = payload
            .get("modelID")
            .and_then(|value| value.as_str())
            .and_then(normalized_string)
            .unwrap_or_else(|| "unknown".to_string());
        let usage = opencode_tokens_usage(payload.get("tokens").unwrap_or(&Value::Null));
        if usage.total_tokens() <= 0 && usage.cached_input_tokens <= 0 {
            continue;
        }
        result.entries.push(HistoryEntry {
            source: source.to_string(),
            session_id: session_id.clone(),
            external_session_id: Some(session_id.clone()),
            session_title: title
                .as_deref()
                .and_then(normalized_string)
                .or_else(|| Some(project.name.clone())),
            timestamp,
            model: Some(model),
            input_tokens: usage.input_tokens,
            output_tokens: usage.output_tokens,
            cached_input_tokens: usage.cached_input_tokens,
            reasoning_output_tokens: usage.reasoning_output_tokens,
            usage_amounts: Vec::new(),
        });
    }
    Some(result)
}

fn parse_opencode_legacy_message_file(
    source: &str,
    project: &AIHistoryProjectRequest,
    file_path: &Path,
) -> ParsedHistory {
    let mut result = ParsedHistory::default();
    let Some(payload) = read_small_json_value(file_path) else {
        return result;
    };
    let Some(root_path) = payload
        .get("path")
        .and_then(|value| value.get("root"))
        .and_then(|value| value.as_str())
    else {
        return result;
    };
    if !paths_equivalent(Some(root_path), &project.path) {
        return result;
    }
    let Some(timestamp) = payload
        .get("time")
        .and_then(|value| value.get("created"))
        .and_then(value_to_string)
        .and_then(|value| parse_opencode_timestamp(&value))
    else {
        return result;
    };
    let session_id = file_path
        .parent()
        .and_then(|path| path.file_name())
        .and_then(|value| value.to_str())
        .and_then(normalized_string)
        .unwrap_or_else(|| file_path.display().to_string());
    let kind = if payload.get("role").and_then(|value| value.as_str()) == Some("user") {
        HistoryEventKind::Request
    } else {
        HistoryEventKind::Activity
    };
    result.events.push(HistoryEvent {
        source: source.to_string(),
        session_id: session_id.clone(),
        timestamp,
        kind,
    });
    let model = payload
        .get("modelID")
        .and_then(|value| value.as_str())
        .and_then(normalized_string)
        .unwrap_or_else(|| "unknown".to_string());
    let usage = opencode_tokens_usage(payload.get("tokens").unwrap_or(&Value::Null));
    if usage.total_tokens() > 0 || usage.cached_input_tokens > 0 {
        result.entries.push(HistoryEntry {
            source: source.to_string(),
            session_id: session_id.clone(),
            external_session_id: Some(session_id),
            session_title: Some(project.name.clone()),
            timestamp,
            model: Some(model),
            input_tokens: usage.input_tokens,
            output_tokens: usage.output_tokens,
            cached_input_tokens: usage.cached_input_tokens,
            reasoning_output_tokens: usage.reasoning_output_tokens,
            usage_amounts: Vec::new(),
        });
    }
    result
}

fn opencode_session_matches_project(directory: &str, sub_path: &str, project_path: &str) -> bool {
    if paths_equivalent(Some(directory), project_path) {
        return true;
    }
    let sub_path = sub_path.trim_matches('/');
    if sub_path.is_empty() {
        return false;
    }
    let candidate = Path::new(directory).join(sub_path);
    candidate
        .to_str()
        .map(|path| paths_equivalent(Some(path), project_path))
        .unwrap_or(false)
}

fn opencode_epoch_value_seconds(value: i64) -> f64 {
    let value = value.max(0);
    if value >= 10_000_000_000 {
        value as f64 / 1000.0
    } else {
        value as f64
    }
}

fn opencode_model_from_value(value: &str) -> Option<String> {
    normalized_string(value).and_then(|value| {
        serde_json::from_str::<Value>(&value)
            .ok()
            .and_then(|root| {
                root.get("id")
                    .and_then(|value| value.as_str())
                    .or_else(|| root.get("modelID").and_then(|value| value.as_str()))
                    .or_else(|| root.get("model").and_then(|value| value.as_str()))
                    .and_then(normalized_string)
            })
            .or(Some(value))
    })
}

fn opencode_message_model(data: &Value) -> Option<String> {
    data.get("model")
        .and_then(|value| value.as_str())
        .and_then(opencode_model_from_value)
        .or_else(|| {
            data.get("model")
                .and_then(|value| (!value.is_null()).then(|| value.to_string()))
                .and_then(|value| opencode_model_from_value(&value))
        })
        .or_else(|| {
            data.get("modelID")
                .and_then(|value| value.as_str())
                .and_then(opencode_model_from_value)
        })
        .or_else(|| {
            data.get("model_id")
                .and_then(|value| value.as_str())
                .and_then(opencode_model_from_value)
        })
}

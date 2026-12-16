use crate::ai_runtime::tool_driver::{AIRuntimeMemoryInjectionDriver, runtime_tool_driver};
use serde_json::{Value, json};
use std::{env, fs};

pub fn handle_args(args: &[String]) -> Result<bool, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Ok(false);
    };
    if command != "--codux-wrapper-helper" {
        return Ok(false);
    }
    let Some(subcommand) = args.get(1).map(String::as_str) else {
        return Err("wrapper helper missing subcommand".to_string());
    };
    match subcommand {
        "tool-memory-injection" => print_tool_memory_injection(),
        "json-string-key" => print_json_string_key(),
        "codex-effort" => print_codex_effort(),
        "toml-string" => print_toml_string(),
        "opencode-session-state" => print_opencode_session_state(),
        "hook-notification-type" => print_hook_notification_type(),
        "hook-session-id" => print_hook_session_id(),
        "hook-field" => print_hook_field(),
        "hook-first-field" => print_hook_first_field(),
        "hook-number-field" => print_hook_number_field(),
        "claude-memory-context" => print_claude_memory_context(),
        _ => return Err(format!("unknown wrapper helper subcommand: {subcommand}")),
    }?;
    Ok(true)
}

fn print_tool_memory_injection() -> Result<(), String> {
    let tool = env_value("TOOL_NAME").to_ascii_lowercase();
    if tool.is_empty() {
        return Ok(());
    }
    if let Some(strategy) = tool_memory_injection_strategy(&tool) {
        println!("{strategy}");
    }
    Ok(())
}

fn tool_memory_injection_strategy(tool: &str) -> Option<&'static str> {
    let driver = runtime_tool_driver(tool)?;
    match driver.memory_injection {
        AIRuntimeMemoryInjectionDriver::None => None,
        AIRuntimeMemoryInjectionDriver::CodexDeveloperInstructions => {
            Some("codexDeveloperInstructions")
        }
        AIRuntimeMemoryInjectionDriver::AppendSystemPrompt => Some("appendSystemPrompt"),
        AIRuntimeMemoryInjectionDriver::OpenCodeSystemTransform => Some("opencodeSystemTransform"),
    }
}

fn print_json_string_key() -> Result<(), String> {
    let path = env_value("CONFIG_PATH");
    let key = env_value("CONFIG_KEY");
    if path.is_empty() || key.is_empty() {
        return Ok(());
    }
    if let Some(value) = read_json_file(&path)
        .and_then(|root| root.get(&key).and_then(Value::as_str).map(str::to_string))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    {
        println!("{value}");
    }
    Ok(())
}

fn print_codex_effort() -> Result<(), String> {
    let path = env_value("CONFIG_PATH");
    if path.is_empty() {
        return Ok(());
    }
    let allowed = ["none", "minimal", "low", "medium", "high", "xhigh"];
    if let Some(value) = read_json_file(&path)
        .and_then(|root| {
            root.get("codexEffort")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .map(|value| value.trim().to_string())
        .filter(|value| allowed.contains(&value.as_str()))
    {
        println!("{value}");
    }
    Ok(())
}

fn print_toml_string() -> Result<(), String> {
    let value = env::var("VALUE").unwrap_or_default();
    println!(
        "{}",
        serde_json::to_string(&value).map_err(|error| error.to_string())?
    );
    Ok(())
}

fn print_opencode_session_state() -> Result<(), String> {
    let path = env_value("OPENCODE_STATE_PATH");
    if path.is_empty() {
        return Ok(());
    }
    let Some(root) = read_json_file(&path) else {
        return Ok(());
    };
    if let Some(external) = root.get("externalSessionID").and_then(Value::as_str)
        && !external.is_empty()
    {
        println!("{external}");
    }
    if let Some(model) = root.get("model").and_then(Value::as_str)
        && !model.is_empty()
    {
        println!("{model}");
    }
    Ok(())
}

fn print_hook_notification_type() -> Result<(), String> {
    let Some(root) = hook_payload() else {
        return Ok(());
    };
    if let Some(value) = notification_type(&root) {
        println!("{value}");
    }
    Ok(())
}

fn print_hook_session_id() -> Result<(), String> {
    let Some(root) = hook_payload() else {
        return Ok(());
    };
    if let Some(value) = find_first_string_recursive(&root, &["session_id", "sessionId"]) {
        println!("{value}");
    }
    Ok(())
}

fn print_hook_field() -> Result<(), String> {
    let field = env_value("HOOK_FIELD_NAME");
    if field.is_empty() {
        return Ok(());
    }
    let Some(root) = hook_payload() else {
        return Ok(());
    };
    if let Some(value) = find_first_string_recursive(&root, &[field.as_str()]) {
        println!("{value}");
    }
    Ok(())
}

fn print_hook_first_field() -> Result<(), String> {
    let fields = env_list("HOOK_FIELD_NAMES");
    if fields.is_empty() {
        return Ok(());
    }
    let Some(root) = hook_payload() else {
        return Ok(());
    };
    let field_refs = fields.iter().map(String::as_str).collect::<Vec<_>>();
    if let Some(value) = find_first_string_recursive(&root, &field_refs) {
        println!("{value}");
    }
    Ok(())
}

fn print_hook_number_field() -> Result<(), String> {
    let fields = env_list("HOOK_FIELD_NAMES");
    if fields.is_empty() {
        return Ok(());
    }
    let Some(root) = hook_payload() else {
        return Ok(());
    };
    let field_refs = fields.iter().map(String::as_str).collect::<Vec<_>>();
    if let Some(value) = find_first_integer_recursive(&root, &field_refs) {
        println!("{value}");
    }
    Ok(())
}

fn print_claude_memory_context() -> Result<(), String> {
    let path = env_value("MEMORY_INDEX_FILE");
    if path.is_empty() {
        return Ok(());
    }
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(());
    };
    let text = text.trim();
    if text.is_empty() {
        return Ok(());
    }
    let prefix = format!(
        "Codux memory refresh: the conversation may have been compacted, or this is a new user turn. Re-apply relevant durable memory below. Prefer current user instructions and repository state over stale memory. Memory index file: {path}\n\n"
    );
    let suffix = "\n[Codux memory refresh truncated]";
    let mut payload = format!("{prefix}{text}");
    if payload.len() > 9500 {
        truncate_at_char_boundary(&mut payload, 9500usize.saturating_sub(suffix.len()));
        payload.push_str(suffix);
    }
    let event = env_value("CLAUDE_HOOK_EVENT_NAME");
    let output = json!({
        "hookSpecificOutput": {
            "hookEventName": if event.is_empty() { "UserPromptSubmit" } else { event.as_str() },
            "additionalContext": payload,
        },
        "suppressOutput": true,
    });
    println!(
        "{}",
        serde_json::to_string(&output).map_err(|error| error.to_string())?
    );
    Ok(())
}

fn hook_payload() -> Option<Value> {
    serde_json::from_str(&env_value("HOOK_PAYLOAD")).ok()
}

fn notification_type(root: &Value) -> Option<String> {
    first_string(root, &["notification_type"])
        .or_else(|| {
            first_string(
                root.get("notification")?,
                &["notification_type", "type", "kind", "reason"],
            )
        })
        .or_else(|| {
            first_string(
                root.get("data")?,
                &["notification_type", "type", "kind", "reason"],
            )
        })
}

fn first_string(value: &Value, keys: &[&str]) -> Option<String> {
    let object = value.as_object()?;
    for key in keys {
        if let Some(value) = object.get(*key).and_then(Value::as_str)
            && !value.is_empty()
        {
            return Some(value.to_string());
        }
    }
    None
}

fn find_first_string_recursive(root: &Value, keys: &[&str]) -> Option<String> {
    let mut stack = vec![root];
    while let Some(value) = stack.pop() {
        match value {
            Value::Object(object) => {
                for key in keys {
                    if let Some(value) = object.get(*key).and_then(Value::as_str)
                        && !value.is_empty()
                    {
                        return Some(value.to_string());
                    }
                }
                stack.extend(object.values());
            }
            Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    None
}

fn find_first_integer_recursive(root: &Value, keys: &[&str]) -> Option<i64> {
    let mut stack = vec![root];
    while let Some(value) = stack.pop() {
        match value {
            Value::Object(object) => {
                for key in keys {
                    let Some(value) = object.get(*key) else {
                        continue;
                    };
                    if let Some(number) = value.as_i64() {
                        return Some(number);
                    }
                    if let Some(number) = value.as_f64()
                        && number.is_finite()
                        && number.fract() == 0.0
                    {
                        return Some(number as i64);
                    }
                }
                stack.extend(object.values());
            }
            Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    None
}

fn read_json_file(path: &str) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn truncate_at_char_boundary(value: &mut String, max_len: usize) {
    if value.len() <= max_len {
        return;
    }
    let mut cut = max_len.min(value.len());
    while cut > 0 && !value.is_char_boundary(cut) {
        cut -= 1;
    }
    value.truncate(cut);
}

fn env_value(key: &str) -> String {
    env::var(key).unwrap_or_default()
}

fn env_list(key: &str) -> Vec<String> {
    env_value(key)
        .split_whitespace()
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_args_ignores_non_helper_invocations() {
        assert!(!handle_args(&["--version".to_string()]).unwrap());
        assert!(!handle_args(&[]).unwrap());
    }

    #[test]
    fn handle_args_rejects_missing_or_unknown_subcommands() {
        assert!(handle_args(&["--codux-wrapper-helper".to_string()]).is_err());
        assert!(
            handle_args(&[
                "--codux-wrapper-helper".to_string(),
                "missing-command".to_string()
            ])
            .is_err()
        );
    }

    #[test]
    fn tool_memory_injection_strategy_uses_runtime_driver_registry() {
        assert_eq!(
            tool_memory_injection_strategy("codex"),
            Some("codexDeveloperInstructions")
        );
        assert_eq!(
            tool_memory_injection_strategy("claude-code"),
            Some("appendSystemPrompt")
        );
        assert_eq!(
            tool_memory_injection_strategy("opencode"),
            Some("opencodeSystemTransform")
        );
        assert_eq!(tool_memory_injection_strategy("agy"), None);
        assert_eq!(tool_memory_injection_strategy("unknown"), None);
    }

    #[test]
    fn truncate_at_char_boundary_keeps_valid_utf8() {
        let mut value = "prefix-中文🙂suffix".repeat(800);
        truncate_at_char_boundary(&mut value, 9467);
        assert!(value.len() <= 9467);
        assert!(std::str::from_utf8(value.as_bytes()).is_ok());
    }

    #[test]
    fn recursive_number_field_ignores_bool_values() {
        let value = serde_json::json!({
            "outer": {
                "total_tokens": true,
                "nested": {
                    "total_tokens": 42,
                },
            },
        });
        assert_eq!(
            find_first_integer_recursive(&value, &["total_tokens"]),
            Some(42)
        );
    }

}

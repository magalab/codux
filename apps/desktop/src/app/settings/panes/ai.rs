use super::developer::{RuntimeToolBlockInput, settings_runtime_tool_block};
use super::widgets::*;
use super::*;

pub(super) fn settings_ai_pane(
    settings: &SettingsSummary,
    permissions: &ToolPermissionsSummary,
    window: &mut Window,
    cx: &mut Context<CoduxApp>,
) -> AnyElement {
    let language = settings.language.as_str();
    let runtime_tool_rows = vec![
        settings_runtime_tool_block(
            RuntimeToolBlockInput {
                label: settings_text(
                    language,
                    "settings.ai.tool.configuration_format",
                    "%@ Configuration",
                )
                .replace("%@", "Codex"),
                tool_key: "codex",
                model_key: "codexModel",
                permission: &permissions.codex,
                model: &permissions.codex_model,
                placeholder: "gpt-5.5",
                include_permission: true,
                include_codex_effort: true,
                codex_effort: &permissions.codex_effort,
                language,
            },
            window,
            cx,
        ),
        settings_runtime_tool_block(
            RuntimeToolBlockInput {
                label: settings_text(
                    language,
                    "settings.ai.tool.configuration_format",
                    "%@ Configuration",
                )
                .replace("%@", "Claude Code"),
                tool_key: "claudeCode",
                model_key: "claudeCodeModel",
                permission: &permissions.claude_code,
                model: &permissions.claude_code_model,
                placeholder: "claude-sonnet-4.5",
                include_permission: true,
                include_codex_effort: false,
                codex_effort: &permissions.codex_effort,
                language,
            },
            window,
            cx,
        ),
        settings_runtime_tool_block(
            RuntimeToolBlockInput {
                label: settings_text(
                    language,
                    "settings.ai.tool.configuration_format",
                    "%@ Configuration",
                )
                .replace("%@", "Agy"),
                tool_key: "agy",
                model_key: "agyModel",
                permission: &permissions.agy,
                model: &permissions.agy_model,
                placeholder: "gemini-2.5-pro",
                include_permission: true,
                include_codex_effort: false,
                codex_effort: &permissions.codex_effort,
                language,
            },
            window,
            cx,
        ),
        settings_runtime_tool_block(
            RuntimeToolBlockInput {
                label: settings_text(
                    language,
                    "settings.ai.tool.configuration_format",
                    "%@ Configuration",
                )
                .replace("%@", "OpenCode"),
                tool_key: "opencode",
                model_key: "opencodeModel",
                permission: &permissions.opencode,
                model: &permissions.opencode_model,
                placeholder: "gpt-5.5",
                include_permission: true,
                include_codex_effort: false,
                codex_effort: &permissions.codex_effort,
                language,
            },
            window,
            cx,
        ),
    ];

    settings_form(vec![
        settings_card(
            Some(settings_text(
                language,
                "settings.ai.section.runtime_tools",
                "Runtime Tools",
            )),
            Some(settings_text(
                language,
                "settings.tools.hint",
                "These defaults are written to the runtime wrapper permission file.",
            )),
            runtime_tool_rows,
            cx,
        )
        .into_any_element(),
    ])
    .into_any_element()
}

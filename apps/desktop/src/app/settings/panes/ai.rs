use super::options::*;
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

struct RuntimeToolBlockInput<'a> {
    label: String,
    tool_key: &'static str,
    model_key: &'static str,
    permission: &'a str,
    model: &'a str,
    placeholder: &'static str,
    include_permission: bool,
    include_codex_effort: bool,
    codex_effort: &'a str,
    language: &'a str,
}

fn settings_runtime_tool_block(
    input: RuntimeToolBlockInput<'_>,
    window: &mut Window,
    cx: &mut Context<CoduxApp>,
) -> AnyElement {
    let RuntimeToolBlockInput {
        label,
        tool_key,
        model_key,
        permission,
        model,
        placeholder,
        include_permission,
        include_codex_effort,
        codex_effort,
        language,
    } = input;
    let mut children = vec![
        div()
            .text_size(rems(0.875))
            .line_height(rems(1.125))
            .text_color(color(theme::TEXT))
            .child(label)
            .into_any_element(),
    ];
    if include_permission {
        children.push(
            settings_row(
                settings_text(
                    language,
                    "settings.ai.permission.full_access_toggle",
                    "Full Access",
                ),
                None,
                settings_select_impl(
                    tool_key,
                    permission,
                    runtime_tool_permission_options(language),
                    window,
                    cx,
                    language,
                    move |app, value, window, cx| {
                        app.set_runtime_tool_permission(tool_key, value, window, cx)
                    },
                ),
            )
            .into_any_element(),
        );
    }
    children.push(
        settings_row(
            settings_text(language, "settings.ai.tool.default_model", "Default Model"),
            None,
            settings_text_input(
                SharedString::from(format!("settings-{model_key}")),
                model,
                placeholder,
                false,
                window,
                cx,
                move |app, value, window, cx| {
                    app.set_runtime_tool_model(model_key, value, window, cx)
                },
            ),
        )
        .into_any_element(),
    );
    if include_codex_effort {
        children.push(
            settings_row(
                settings_text(
                    language,
                    "settings.ai.tool.reasoning_effort",
                    "Reasoning Effort",
                ),
                None,
                settings_select_impl(
                    "settings-codex-effort",
                    codex_effort,
                    codex_effort_options(language),
                    window,
                    cx,
                    language,
                    |app, value, window, cx| app.set_codex_effort(value, window, cx),
                ),
            )
            .into_any_element(),
        );
    }

    div()
        .py(px(12.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .children(children)
        .into_any_element()
}

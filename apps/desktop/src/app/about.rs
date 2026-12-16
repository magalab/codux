use super::*;
use crate::app::window_actions::{AuxiliaryWindowSlot, AuxiliaryWindowSpec};
use codux_runtime::{
    app_info::DiagnosticsExportRequest,
    dialog::{DialogFilter, LocalizedAlertDialogRequest, LocalizedSaveDialogRequest},
};
const CODUX_WEBSITE_URL: &str = "https://github.com/magalab/codux";
const CODUX_GITHUB_URL: &str = "https://github.com/magalab/codux";
const CODUX_IDENTIFIER: &str = "com.duxweb.codux";

impl CoduxApp {
    pub(in crate::app) fn about_workspace(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let locale = locale_from_language_setting(&self.state.settings.language);
        let about = self
            .runtime_service
            .about_metadata(env!("CARGO_PKG_VERSION"), CODUX_IDENTIFIER);
        child_window_shell(
            translate(&locale, "menu.app.about_format", "About Codux").replace("%@", "Codux"),
            cx,
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .items_center()
                .bg(color(theme::BG))
                .text_color(color(theme::TEXT))
                .child(div().h(px(18.0)).flex_shrink_0())
                .child(about_icon_mark())
                .child(
                    div()
                        .mt(px(14.0))
                        .text_size(rems(1.25))
                        .line_height(rems(1.5))
                        .font_weight(FontWeight::BOLD)
                        .child(about.name.clone()),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .text_size(rems(0.75))
                        .line_height(rems(1.0))
                        .text_color(color(theme::TEXT_MUTED))
                        .child(about.version.clone()),
                )
                .child(
                    div()
                        .mt(px(22.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(rems(0.75))
                                .line_height(rems(1.0))
                                .text_color(color(theme::TEXT_MUTED))
                                .child(translate(
                                    &locale,
                                    "about.tagline",
                                    "AI-Powered Terminal Workspace",
                                )),
                        )
                        .child(
                            div()
                                .text_size(rems(0.75))
                                .line_height(rems(1.0))
                                .text_color(color(theme::TEXT_DIM))
                                .child(translate(
                                    &locale,
                                    "about.copyright",
                                    "Copyright (c) 2025 Codux contributors",
                                )),
                        ),
                )
                .child(about_action_row(&locale, cx)),
        )
    }

    pub(in crate::app) fn open_about_window(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_auxiliary_window(
            AuxiliaryWindowSpec {
                slot: AuxiliaryWindowSlot::About,
                title: SharedString::from("About Codux"),
                size: size(px(380.0), px(380.0)),
                min_size: size(px(360.0), px(360.0)),
                already_open_message: "about window already opened",
                opened_message: "about window opened",
                failed_prefix: "failed to open about window",
            },
            cx,
            |state, runtime, runtime_service, _window, _cx| {
                let mut app =
                    CoduxApp::new_settings_window_from_state(state, runtime, runtime_service);
                app.window_mode = AppWindowMode::About;
                app
            },
            |_view, _window, _cx| {},
        );
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_update_dialog_window(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self
            .runtime_service
            .open_url("https://github.com/magalab/codux/releases/latest")
        {
            Ok(()) => self.status_message = "Codux releases opened".to_string(),
            Err(error) => self.status_message = format!("failed to open Codux releases: {error}"),
        }
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_memory_manager_window(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {}

    pub(in crate::app) fn open_codux_website(&mut self, cx: &mut Context<Self>) {
        match self.runtime_service.open_url(CODUX_WEBSITE_URL) {
            Ok(()) => self.status_message = "Codux website opened".to_string(),
            Err(error) => self.status_message = format!("failed to open Codux website: {error}"),
        }
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_codux_github(&mut self, cx: &mut Context<Self>) {
        match self.runtime_service.open_url(CODUX_GITHUB_URL) {
            Ok(()) => self.status_message = "Codux GitHub opened".to_string(),
            Err(error) => self.status_message = format!("failed to open Codux GitHub: {error}"),
        }
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_user_agreement(&mut self, cx: &mut Context<Self>) {
        let language = self.state.settings.language.clone();
        let service = self.runtime_service.clone();
        self.status_message = "opening user agreement".to_string();
        cx.spawn(async move |_: gpui::WeakEntity<Self>, _cx| {
            let _ = service.localized_alert_dialog(LocalizedAlertDialogRequest {
                title: translate(&language, "about.user_agreement", "User Agreement"),
                message: [
                    translate(
                        &language,
                        "about.user_agreement_body",
                        "By using it, you understand that terminal, Git, and AI activity features read local project metadata and runtime state, but do not proactively upload your project contents.",
                    ),
                    translate(
                        &language,
                        "about.user_agreement_data",
                        "Codux only reads the local state needed to display terminal sessions, Git repository status, AI tool activity, and local statistics.",
                    ),
                    translate(
                        &language,
                        "about.user_agreement_responsibility",
                        "You are responsible for your local environment, file permissions, repository credentials, notification permissions, and any commands executed inside the terminal.",
                    ),
                    translate(
                        &language,
                        "about.user_agreement_license",
                        "Codux is distributed as open-source software under the GPL-3.0 license.",
                    ),
                ]
                .join("\n\n"),
                button_label: translate(&language, "common.ok", "OK"),
            });
        })
        .detach();
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_runtime_log(&mut self, cx: &mut Context<Self>) {
        self.runtime_trace("help", "open_runtime_log");
        match self.runtime_service.open_runtime_log() {
            Ok(()) => self.status_message = "runtime log opened".to_string(),
            Err(error) => self.status_message = format!("failed to open runtime log: {error}"),
        }
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_live_log(&mut self, cx: &mut Context<Self>) {
        self.runtime_trace("help", "open_live_log");
        match self.runtime_service.open_live_log() {
            Ok(()) => self.status_message = "live log opened".to_string(),
            Err(error) => self.status_message = format!("failed to open live log: {error}"),
        }
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn export_diagnostics(&mut self, cx: &mut Context<Self>) {
        self.runtime_trace("help", "export_diagnostics choose_destination");
        self.status_message = "choosing diagnostics destination".to_string();
        self.invalidate_status_bar(cx);

        let service = self.runtime_service.clone();
        let save_request = LocalizedSaveDialogRequest {
            title: self.text("about.diagnostics.export", "Export Diagnostics"),
            message: self.text(
                "about.diagnostics.export.message",
                "Choose where to save the diagnostics report.",
            ),
            prompt: self.text("common.save", "Save"),
            default_path: Some(format!("codux-diagnostics-{}.json", timestamp_slug())),
            filters: vec![DialogFilter {
                _name: "JSON".to_string(),
                extensions: vec!["json".to_string()],
            }],
            can_create_directories: Some(true),
        };
        let about = service.about_metadata(env!("CARGO_PKG_VERSION"), CODUX_IDENTIFIER);

        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                let Some(destination) = service.localized_save_dialog(save_request)? else {
                    return Ok(None);
                };
                service
                    .export_diagnostics(
                        DiagnosticsExportRequest {
                            destination_path: destination,
                        },
                        about,
                    )
                    .map(Some)
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);

            let _ = this.update(cx, |app, cx| {
                match result {
                    Ok(Some(result)) => {
                        app.runtime_trace(
                            "help",
                            &format!(
                                "export_diagnostics success path={} bytes={}",
                                result.path, result.bytes
                            ),
                        );
                        app.status_message = format!(
                            "diagnostics exported: {} ({} bytes)",
                            result.path, result.bytes
                        );
                    }
                    Ok(None) => {
                        app.status_message = "diagnostics export canceled".to_string();
                    }
                    Err(error) => {
                        app.runtime_trace(
                            "help",
                            &format!("export_diagnostics failed error={error}"),
                        );
                        app.status_message = format!("failed to export diagnostics: {error}");
                    }
                }
                app.invalidate_status_bar(cx);
            });
        })
        .detach();
    }
}

fn about_icon_mark() -> impl IntoElement {
    div()
        .size(px(96.0))
        .rounded(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .child(
            img("icons/icon.png")
                .size(px(96.0))
                .object_fit(ObjectFit::Contain),
        )
}

fn about_action_row(locale: &str, cx: &mut Context<CoduxApp>) -> impl IntoElement {
    let tr = |key: &str, fallback: &str| translate(locale, key, fallback);
    div()
        .mt(px(24.0))
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(px(8.0))
        .child(about_button(
            "about-agreement",
            tr("about.agreement", "Agreement"),
            HeroIconName::DocumentText,
            cx,
            |app, _event, _window, cx| app.open_user_agreement(cx),
        ))
        .child(about_button(
            "about-website",
            tr("about.website", "Website"),
            HeroIconName::ArrowTopRightOnSquare,
            cx,
            |app, _event, _window, cx| app.open_codux_website(cx),
        ))
        .child(about_button(
            "about-check-updates",
            tr("about.updates", "Check for Updates"),
            HeroIconName::ArrowPath,
            cx,
            |app, _event, window, cx| app.open_update_dialog_window(window, cx),
        ))
}

fn about_button(
    id: &'static str,
    label: String,
    icon: HeroIconName,
    cx: &mut Context<CoduxApp>,
    on_click: impl Fn(&mut CoduxApp, &gpui::ClickEvent, &mut Window, &mut Context<CoduxApp>) + 'static,
) -> impl IntoElement {
    Button::new(id)
        .secondary()
        .compact()
        .text_color(cx.theme().secondary_foreground)
        .on_click(cx.listener(on_click))
        .child(
            div()
                .h(px(22.0))
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(rems(0.75))
                .line_height(rems(1.0))
                .text_color(cx.theme().secondary_foreground)
                .child(Icon::new(icon).size_3())
                .child(label),
        )
}

fn timestamp_slug() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    seconds.to_string()
}

impl CoduxApp {
    pub(in crate::app) fn apply_project_help_action(
        &mut self,
        action_id: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.runtime_trace("help", &format!("action {action_id}"));
        match action_id {
            "help:about" => self.open_about_window(window, cx),
            "help:check-updates" => self.open_update_dialog_window(window, cx),
            "help:star-github" => self.open_codux_github(cx),
            "help:open-folder" => self.open_project_folder_from_dialog(window, cx),
            "help:export-diagnostics" => self.export_diagnostics(cx),
            "help:runtime-log" => self.open_runtime_log(cx),
            "help:live-log" => self.open_live_log(cx),
            "help:website" => self.open_codux_website(cx),
            "help:github" => self.open_codux_github(cx),
            _ => {}
        }
    }
}

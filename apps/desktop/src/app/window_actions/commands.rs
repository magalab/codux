use super::*;

impl CoduxApp {
    pub(in crate::app) fn open_settings_window(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_settings_window_with_pane(SettingsPane::General, cx);
    }

    pub(in crate::app) fn open_settings_window_with_pane(
        &mut self,
        pane: SettingsPane,
        cx: &mut Context<Self>,
    ) {
        let pane_label = pane.label(&self.state.settings.language);
        let opened = self.open_auxiliary_window(
            AuxiliaryWindowSpec {
                slot: AuxiliaryWindowSlot::Settings,
                title: SharedString::from("Codux Settings"),
                size: size(px(980.0), px(720.0)),
                min_size: size(px(760.0), px(560.0)),
                already_open_message: "settings window already opened",
                opened_message: "settings window opened",
                failed_prefix: "failed to open settings window",
            },
            cx,
            move |state, runtime, runtime_service, window, cx| {
                let mut app =
                    CoduxApp::new_settings_window_from_state(state, runtime, runtime_service);
                app.active_settings_pane = pane;
                let _ = (window, cx);
                app
            },
            |view, _window, cx| {
                view.update(cx, |app, cx| app.start_settings_remote_snapshot_loop(cx));
            },
        );

        if opened {
            self.status_message = format!("{}: {pane_label}", self.status_message);
        }
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_remote_settings_window(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_settings_window_with_pane(SettingsPane::Remote, cx);
    }

    pub(in crate::app) fn show_system_error_alert(
        &mut self,
        title: String,
        message: String,
        cx: &mut Context<Self>,
    ) {
        let service = self.runtime_service.clone();
        let button_label = self.text("common.ok", "OK");
        cx.spawn(async move |_: gpui::WeakEntity<Self>, _cx| {
            let _ = codux_runtime::async_runtime::spawn_blocking(move || {
                service.localized_alert_dialog(LocalizedAlertDialogRequest {
                    title,
                    message,
                    button_label,
                })
            })
            .await;
        })
        .detach();
    }
}

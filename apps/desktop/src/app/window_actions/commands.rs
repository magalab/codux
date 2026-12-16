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

    pub(in crate::app) fn open_git_clone_window(&mut self, cx: &mut Context<Self>) {
        let labels = GitSidebarLabels::load(&self.state.settings.language);
        self.open_auxiliary_window(
            AuxiliaryWindowSpec {
                slot: AuxiliaryWindowSlot::GitClone,
                title: SharedString::from(labels.clone_repository.clone()),
                size: size(px(420.0), px(204.0)),
                min_size: size(px(360.0), px(190.0)),
                already_open_message: "Git clone window already opened",
                opened_message: "Git clone window opened",
                failed_prefix: "failed to open Git clone window",
            },
            cx,
            |state, runtime, runtime_service, _window, _cx| {
                let mut app =
                    CoduxApp::new_settings_window_from_state(state, runtime, runtime_service);
                app.window_mode = AppWindowMode::GitClone;
                app.status_message = "Git clone window ready".to_string();
                app
            },
            |_view, _window, _cx| {},
        );
        self.invalidate_status_bar(cx);
    }

    pub(in crate::app) fn open_git_credentials_window(&mut self, cx: &mut Context<Self>) {
        let labels = GitSidebarLabels::load(&self.state.settings.language);
        let project_id = self.git_credential_project_id.clone();
        let project_name = self.git_credential_project_name.clone();
        let project_path = self.git_credential_project_path.clone();
        let remote_url = self.git_credential_remote_url.clone();
        let username = self.git_credential_username.clone();
        let error = self.git_credential_error.clone();
        self.open_auxiliary_window(
            AuxiliaryWindowSpec {
                slot: AuxiliaryWindowSlot::GitCredentials,
                title: SharedString::from(labels.credentials_title.clone()),
                size: size(
                    px(GIT_CREDENTIALS_WINDOW_WIDTH),
                    px(GIT_CREDENTIALS_COMPACT_HEIGHT),
                ),
                min_size: size(px(380.0), px(GIT_CREDENTIALS_COMPACT_HEIGHT)),
                already_open_message: "Git credentials window already opened",
                opened_message: "Git credentials window opened",
                failed_prefix: "failed to open Git credentials window",
            },
            cx,
            move |state, runtime, runtime_service, _window, _cx| {
                let mut app =
                    CoduxApp::new_settings_window_from_state(state, runtime, runtime_service);
                app.window_mode = AppWindowMode::GitCredentials;
                app.status_message = "Git credentials window ready".to_string();
                app.git_credential_project_id = project_id;
                app.git_credential_project_name = project_name;
                app.git_credential_project_path = project_path;
                app.git_credential_remote_url = remote_url;
                app.git_credential_username = username;
                app.git_credential_error = error;
                app
            },
            |view, window, cx| {
                let expanded = view.read(cx).git_credential_error.is_some();
                resize_git_credentials_window(window, expanded);
            },
        );
        self.invalidate_status_bar(cx);
    }
}

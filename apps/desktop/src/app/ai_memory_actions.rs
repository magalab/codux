use super::*;

impl CoduxApp {
    pub(super) fn schedule_ai_index_progress_expiry(
        &self,
        generation: u64,
        cx: &mut Context<Self>,
    ) {
        let timer = cx.background_executor().clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            timer.timer(Duration::from_secs(3)).await;
            let _ = this.update(cx, |app, cx| {
                if app.ai_index_progress_generation == generation {
                    app.invalidate_memory_panel(cx);
                }
            });
        })
        .detach();
    }


    pub(super) fn selected_ai_session(&self) -> Option<&AISessionSummary> {
        self.selected_ai_session_id.as_deref().and_then(|id| {
            self.state
                .ai_history
                .sessions
                .iter()
                .find(|session| session.id == id)
        })
    }

    pub(super) fn normalize_selected_ai_session(&mut self) {
        let selected_still_exists = self
            .selected_ai_session_id
            .as_deref()
            .map(|id| {
                self.state
                    .ai_history
                    .sessions
                    .iter()
                    .any(|session| session.id == id)
            })
            .unwrap_or(false);
        if !selected_still_exists {
            self.selected_ai_session_id = None;
            self.state.ai_session_detail = None;
        }
        if self
            .ai_session_delete_confirm_id
            .as_deref()
            .map(|id| {
                !self
                    .state
                    .ai_history
                    .sessions
                    .iter()
                    .any(|session| session.id == id)
            })
            .unwrap_or(false)
        {
            self.ai_session_delete_confirm_id = None;
        }
    }

    pub(super) fn reload_selected_ai_session_detail(&mut self) {
        if self.state.selected_project.is_none() {
            self.state.ai_session_detail = None;
            return;
        }
        let Some(session_id) = self.selected_ai_session_id.as_deref() else {
            self.state.ai_session_detail = None;
            return;
        };
        let Some(project_path) = self.selected_worktree_path() else {
            self.state.ai_session_detail = None;
            return;
        };
        self.state.ai_session_detail = Some(
            self.runtime_service
                .reload_project_ai_session_detail(&project_path, session_id),
        );
    }

    fn remove_ai_session_confirmed(&mut self, session_id: String, cx: &mut Context<Self>) {
        let Some(project) = &self.state.selected_project else {
            self.status_message = "no selected project for AI session removal".to_string();
            self.invalidate_memory_panel(cx);
            return;
        };
        let worktree = super::ai_runtime_status::selected_worktree_info(&self.state);
        let project_request = ai_history_worktree_request(project, worktree.as_ref());
        if !self
            .state
            .ai_history
            .sessions
            .iter()
            .any(|session| session.id == session_id)
        {
            self.status_message = "no AI session to remove".to_string();
            self.invalidate_memory_panel(cx);
            return;
        }
        match self
            .runtime_service
            .remove_indexed_ai_session(project_request, session_id.clone())
        {
            Ok(state) => {
                if let Some(summary) = ai_history_summary_from_project_state(&state) {
                    self.state.ai_history = summary;
                    self.state.refresh_ai_history_stats();
                }
                self.refresh_ai_global_history_summary(cx);
                self.selected_ai_session_id = None;
                self.ai_session_delete_confirm_id = None;
                self.normalize_selected_ai_session();
                self.reload_selected_ai_session_detail();
                self.status_message = "selected AI session removed from index".to_string();
                // Tell connected controllers (pad/phone) to refresh their own AI
                // session list so the deleted row disappears live instead of
                // lingering until reconnect or pull-to-refresh.
                self.runtime_service.broadcast_remote_ai_session_changed();
            }
            Err(error) => {
                self.ai_session_delete_confirm_id = None;
                self.status_message = format!("failed to remove AI session: {error}");
            }
        }
        self.invalidate_memory_panel(cx);
    }

    pub(super) fn request_remove_ai_session(
        &mut self,
        session_id: String,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((session_id, session_title)) = self
            .state
            .ai_history
            .sessions
            .iter()
            .find(|session| session.id == session_id)
            .map(|session| (session.id.clone(), session.title.clone()))
        else {
            self.status_message = "AI session is no longer available".to_string();
            self.normalize_selected_ai_session();
            self.invalidate_memory_panel(cx);
            return;
        };
        self.selected_ai_session_id = Some(session_id.clone());
        self.ai_session_delete_confirm_id = Some(session_id.clone());
        self.reload_selected_ai_session_detail();
        self.status_message = "waiting for AI session removal confirmation".to_string();
        self.invalidate_memory_panel(cx);
        let title = self.text("ai.sessions.delete_title", "Delete Session");
        let message = self
            .text("ai.sessions.delete_confirm_format", "Delete %@?")
            .replace("%@", &session_title);
        let confirm_label = self.text("common.delete", "Delete");
        let cancel_label = self.text("common.cancel", "Cancel");
        let service = self.runtime_service.clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let remove_session_id = session_id.clone();
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.localized_confirm_dialog(LocalizedConfirmDialogRequest {
                    title,
                    message,
                    confirm_label,
                    cancel_label,
                })
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);

            let _ = this.update(cx, |app, cx| match result {
                Ok(true) => app.remove_ai_session_confirmed(remove_session_id, cx),
                Ok(false) => app.cancel_remove_ai_session(cx),
                Err(error) => {
                    app.ai_session_delete_confirm_id = None;
                    app.status_message =
                        format!("failed to show AI session removal confirmation: {error}");
                    app.invalidate_memory_panel(cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn cancel_remove_ai_session(&mut self, cx: &mut Context<Self>) {
        self.ai_session_delete_confirm_id = None;
        self.status_message = "AI session removal cancelled".to_string();
        self.invalidate_memory_panel(cx);
    }

    pub(super) fn refresh_ai_global_history_summary(&mut self, cx: &mut Context<Self>) {
        if self.ai_global_history_refreshing {
            self.ai_global_history_refresh_pending = true;
            return;
        }
        self.ai_global_history_refreshing = true;
        self.ai_global_history_refresh_pending = false;
        let service = self.runtime_service.clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let result = codux_runtime::async_runtime::run_limited_blocking(move || {
                service
                    .indexed_global_ai_history_summary()
                    .map(normalized_global_ai_history_snapshot_to_summary)
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);
            let _ = this.update(cx, |app, cx| {
                app.ai_global_history_refreshing = false;
                if let Ok(summary) = result {
                    app.state.set_ai_global_history(summary);
                }
                let rerun = app.ai_global_history_refresh_pending;
                app.ai_global_history_refresh_pending = false;
                app.invalidate_ui(cx, [UiRegion::StatusBar]);
                if app.workspace_view == WorkspaceView::Stats {
                    app.invalidate_ui_region(cx, UiRegion::WorkspaceBody);
                }
                if rerun {
                    app.refresh_ai_global_history_summary(cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn restore_selected_ai_session(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.selected_project.is_none() {
            self.status_message = "no selected project for AI session restore".to_string();
            self.invalidate_memory_panel(cx);
            return;
        }
        let Some(session) = self.selected_ai_session().cloned() else {
            self.status_message = "no AI session to restore".to_string();
            self.invalidate_memory_panel(cx);
            return;
        };
        prepare_memory_launch_artifacts(&self.runtime_service, &self.state);
        self.state.tool_permissions = self.runtime_service.sync_tool_permissions();
        let command = ai_session_restore_command(&session);
        self.restore_ai_session_in_main_split(session.title.clone(), command, window, cx);
    }

    pub(super) fn fork_ai_session_to_tool(
        &mut self,
        session_id: String,
        target_tool: AISessionForkTarget,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(project) = self.state.selected_project.clone() else {
            self.status_message = "no selected project for AI session".to_string();
            self.invalidate_memory_panel(cx);
            return;
        };
        if !self
            .state
            .ai_history
            .sessions
            .iter()
            .any(|session| session.id == session_id)
        {
            self.status_message = "no AI session to continue".to_string();
            self.invalidate_memory_panel(cx);
            return;
        }

        self.state.tool_permissions = self.runtime_service.sync_tool_permissions();
        self.status_message = format!("preparing {} session handoff", target_tool.display_name());
        self.invalidate_memory_panel(cx);

        let service = self.runtime_service.clone();
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let target = target_tool;
            let result = codux_runtime::async_runtime::spawn_blocking(move || {
                service.fork_ai_session(AISessionForkRequest {
                    project_id: project.id,
                    project_name: project.name,
                    project_path: project.path,
                    session_id,
                    target_tool: target,
                })
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);

            let _ = this.update(cx, |app, cx| match result {
                Ok(result) => {
                    let command = ai_session_fork_command(target_tool, &result.prompt_path);
                    app.status_message =
                        format!("prepared {} session handoff", target_tool.display_name());
                    app.restore_ai_session_in_main_split_without_focus(result.title, command, cx);
                }
                Err(error) => {
                    app.status_message = format!("failed to prepare session handoff: {error}");
                    app.invalidate_memory_panel(cx);
                }
            });
        })
        .detach();
    }


    pub(super) fn refresh_ai_stats_panel_async(&mut self, cx: &mut Context<Self>) {
        self.memory_manager_refresh_generation =
            self.memory_manager_refresh_generation.wrapping_add(1);
        let generation = self.memory_manager_refresh_generation;
        self.memory_manager_refreshing = true;
        let service = self.runtime_service.clone();
        let selected_project = self.state.selected_project.clone();
        let scope_id = current_worktree_scope_key(&self.state)
            .map(|scope| scope.worktree_id)
            .or_else(|| selected_project.as_ref().map(|project| project.id.clone()));
        let include_cached = self.state.settings.statistics_mode == "includingCache";
        cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
            let loaded = codux_runtime::async_runtime::spawn_blocking(move || {
                selected_project
                    .as_ref()
                    .filter(|project| project.is_remote())
                    .and_then(|project| {
                        let scope_id = scope_id.as_deref().unwrap_or(project.id.as_str());
                        service
                            .remote_ai_current_sessions(&project.path, scope_id, include_cached)
                            .and_then(Result::ok)
                    })
                    .unwrap_or_default()
            })
            .await
            .map_err(|error| error.to_string());

            let _ = this.update(cx, |app, cx| {
                if app.memory_manager_refresh_generation != generation {
                    return;
                }
                app.memory_manager_refreshing = false;
                if let Ok(remote_ai_current_sessions) = loaded {
                    app.state.remote_ai_current_sessions = remote_ai_current_sessions;
                    app.state.refresh_ai_history_stats();
                }
                app.invalidate_memory_panel(cx);
            });
        })
        .detach();
        self.invalidate_memory_panel(cx);
    }

    pub(super) fn normalize_selected_runtime_session(&mut self) {
        let selected_still_exists = self
            .selected_runtime_terminal_id
            .as_deref()
            .map(|id| {
                self.state
                    .runtime_events
                    .sessions
                    .iter()
                    .any(|session| session.terminal_id == id)
            })
            .unwrap_or(false);
        if !selected_still_exists {
            self.selected_runtime_terminal_id = self
                .state
                .runtime_events
                .sessions
                .first()
                .map(|session| session.terminal_id.clone());
        }
    }
}


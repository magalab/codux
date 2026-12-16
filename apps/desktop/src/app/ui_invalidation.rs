use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(in crate::app) enum UiRegion {
    Root,
    ProjectColumn,
    TaskColumn,
    WorkspaceChrome,
    WorkspaceBody,
    WorkspaceAssistant,
    AIStatsSidebar,
    FileSidebar,
    GitSidebar,
    StatusBar,
}

impl CoduxApp {
    pub(in crate::app) fn invalidate_ui(
        &mut self,
        cx: &mut Context<Self>,
        regions: impl IntoIterator<Item = UiRegion>,
    ) {
        for region in regions {
            self.invalidate_ui_region(cx, region);
        }
    }

    pub(in crate::app) fn invalidate_ui_region(
        &mut self,
        cx: &mut Context<Self>,
        region: UiRegion,
    ) {
        match region {
            UiRegion::StatusBar => {
                if let Some(view) = &self.status_bar_view {
                    let snapshot = self.status_bar_snapshot();
                    let changed = view.update(cx, |view, cx| view.set_snapshot(snapshot, cx));
                    if changed {
                        self.record_ui_performance_event("invalidate", region.label());
                    }
                }
            }
            UiRegion::Root => {
                self.record_ui_performance_event("invalidate", region.label());
                cx.notify();
            }
            UiRegion::ProjectColumn => {
                self.record_ui_performance_event("invalidate", region.label());
                if self.project_column_view.is_some() {
                    let _ = self.project_column_view(cx);
                }
            }
            UiRegion::TaskColumn => {
                self.record_ui_performance_event("invalidate", region.label());
                if self.task_column_view.is_some() {
                    self.update_task_column_child_views(cx);
                }
            }
            UiRegion::WorkspaceChrome => {
                self.record_ui_performance_event("invalidate", region.label());
                if let Some(view) = &self.workspace_toolbar_view {
                    let snapshot = self.workspace_toolbar_snapshot();
                    view.update(cx, |view, cx| view.set_snapshot(snapshot, cx));
                }
            }
            UiRegion::WorkspaceBody => {
                self.record_ui_performance_event("invalidate", region.label());
                if self.workspace_view == WorkspaceView::Terminal {
                    if !self.update_terminal_workspace_view(cx)
                        && let Some(view) = &self.workspace_body_view
                    {
                        view.update(cx, |_view, cx| cx.notify());
                    }
                } else if self.workspace_view == WorkspaceView::Stats {
                    if !self.update_stats_workspace_view(cx)
                        && let Some(view) = &self.workspace_body_view
                    {
                        view.update(cx, |_view, cx| cx.notify());
                    }
                } else if let Some(view) = &self.workspace_body_view {
                    view.update(cx, |_view, cx| cx.notify());
                }
            }
            UiRegion::WorkspaceAssistant => {
                self.record_ui_performance_event("invalidate", region.label());
                if let Some(view) = &self.workspace_assistant_view {
                    let snapshot = self.workspace_assistant_snapshot();
                    view.update(cx, |view, cx| view.set_snapshot(snapshot, cx));
                }
                if let Some(view) = &self.workspace_column_view {
                    view.update(cx, |_view, cx| cx.notify());
                }
            }
            UiRegion::AIStatsSidebar => {
                self.record_ui_performance_event("invalidate", region.label());
                if self.ai_stats_sidebar_view.is_some() {
                    let _ = self.ai_stats_sidebar_view(cx);
                }
            }
            UiRegion::FileSidebar => {
                self.record_ui_performance_event("invalidate", region.label());
                if self.file_sidebar_view.is_some() {
                    let _ = self.file_sidebar_view(cx);
                }
            }
            UiRegion::GitSidebar => {
                self.record_ui_performance_event("invalidate", region.label());
            }
        }
    }

    pub(in crate::app) fn invalidate_workspace(&mut self, cx: &mut Context<Self>) {
        self.invalidate_ui(
            cx,
            [
                UiRegion::WorkspaceChrome,
                UiRegion::WorkspaceBody,
                UiRegion::WorkspaceAssistant,
            ],
        );
    }

    pub(in crate::app) fn invalidate_project_context(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::ProjectColumn,
                UiRegion::TaskColumn,
                UiRegion::WorkspaceChrome,
                UiRegion::WorkspaceBody,
                UiRegion::WorkspaceAssistant,
                UiRegion::AIStatsSidebar,
                UiRegion::FileSidebar,
                UiRegion::GitSidebar,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn invalidate_worktree_context(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::TaskColumn,
                UiRegion::WorkspaceChrome,
                UiRegion::WorkspaceBody,
                UiRegion::WorkspaceAssistant,
                UiRegion::FileSidebar,
                UiRegion::GitSidebar,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn invalidate_status_bar(&mut self, cx: &mut Context<Self>) {
        self.invalidate_ui_region(cx, UiRegion::StatusBar);
    }

    pub(in crate::app) fn invalidate_task_column(&mut self, cx: &mut Context<Self>) {
        self.invalidate_ui_region(cx, UiRegion::TaskColumn);
    }

    pub(in crate::app) fn invalidate_project_shell(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::ProjectColumn,
                UiRegion::TaskColumn,
                UiRegion::WorkspaceChrome,
                UiRegion::WorkspaceBody,
                UiRegion::WorkspaceAssistant,
                UiRegion::AIStatsSidebar,
                UiRegion::FileSidebar,
                UiRegion::GitSidebar,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn invalidate_terminal_workspace(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        // TaskColumn hosts the terminal list; layout/focus changes move its rows.
        self.invalidate_ui(
            cx,
            [
                UiRegion::WorkspaceBody,
                UiRegion::StatusBar,
                UiRegion::TaskColumn,
            ],
        );
    }

    pub(in crate::app) fn invalidate_file_panel(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::FileSidebar,
                UiRegion::WorkspaceBody,
                UiRegion::WorkspaceAssistant,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn invalidate_memory_panel(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::WorkspaceAssistant,
                UiRegion::AIStatsSidebar,
                UiRegion::WorkspaceChrome,
                UiRegion::TaskColumn,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn invalidate_remote_panel(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::WorkspaceAssistant,
                UiRegion::TaskColumn,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn invalidate_project_management(&mut self, cx: &mut Context<Self>) {
        if self.window_mode != AppWindowMode::Main {
            self.invalidate_ui_region(cx, UiRegion::Root);
            return;
        }
        self.invalidate_ui(
            cx,
            [
                UiRegion::ProjectColumn,
                UiRegion::TaskColumn,
                UiRegion::WorkspaceChrome,
                UiRegion::WorkspaceAssistant,
                UiRegion::AIStatsSidebar,
                UiRegion::GitSidebar,
                UiRegion::StatusBar,
            ],
        );
    }

    pub(in crate::app) fn record_ui_state_clear(&mut self, state: &'static str) {
        self.record_ui_performance_event("state_clear", state);
    }

    pub(in crate::app) fn record_ui_performance_dynamic_event(&mut self, _kind: &str, _name: &str) {}

    fn record_ui_performance_event(&mut self, _kind: &'static str, _name: &'static str) {}
}

impl UiRegion {
    fn label(self) -> &'static str {
        match self {
            UiRegion::Root => "root",
            UiRegion::ProjectColumn => "project_column",
            UiRegion::TaskColumn => "task_column",
            UiRegion::WorkspaceChrome => "workspace_chrome",
            UiRegion::WorkspaceBody => "workspace_body",
            UiRegion::WorkspaceAssistant => "workspace_assistant",
            UiRegion::AIStatsSidebar => "ai_stats_sidebar",
            UiRegion::FileSidebar => "file_sidebar",
            UiRegion::GitSidebar => "git_sidebar",
            UiRegion::StatusBar => "status_bar",
        }
    }
}

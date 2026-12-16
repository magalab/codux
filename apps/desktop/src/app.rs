use crate::{
    heroicons::HeroIconName,
    terminal::{TerminalConfig, TerminalLaunchContext, TerminalPane, TerminalView},
    theme::{self, color},
};
use anyhow::Result;
use codux_runtime::{
    ai_history::{AIHistorySummary, AISessionSummary},
    ai_history_indexer::AIHistoryEvent,
    dialog::{
        LocalizedAlertDialogRequest, LocalizedConfirmDialogRequest, LocalizedOpenDialogRequest,
    },
    files::FileChangeEvent,
    git::GitSummary,
    i18n::translate,
    project_activity::ProjectActivityEvent,
    project_open::ProjectOpenApplicationSummary,
    project_store::{
        ProjectCreateRequest, ProjectReorderRequest,
        ProjectRuntimeTarget, ProjectUpdateRequest,
    },
    remote::{
        RemoteDeviceSummary, RemoteHostEvent, RemotePairingInfo, RemotePairingPollResult,
        RemoteSummary,
    },
    runtime_activity::RuntimeActivitySummary,
    runtime_bridge::RuntimeInventory,
    runtime_state::{FileEntry, FileKind, ProjectInfo, RuntimeService, RuntimeState},
    settings::{SettingsSummary, locale_from_language_setting},
    terminal_layout::{
        SplitAxis, TerminalLayoutSummary, TerminalPaneSummary, TerminalSplitNode,
        TerminalTabSummary, TerminalTopGrid,
    },
    terminal_pty::{TerminalManager, TerminalOutputSnapshot, TerminalPtyConfig},
    terminal_runtime::{
        TerminalInputSummary, TerminalRuntimeSessionInput, TerminalRuntimeSessionSummary,
        TerminalRuntimeSummary,
    },
    worktree::{
        ProjectWorktreeGitSummary, WorktreeInfo, WorktreeSnapshot, WorktreeSummary,
        WorktreeTaskInfo,
    },
};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext, Bounds, ClipboardItem, Context, ElementId,
    FocusHandle, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, Length, MouseButton,
    ObjectFit, ParentElement, Pixels, Render, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, Subscription, UniformListScrollHandle, Window,
    WindowAppearance, WindowBounds, WindowControlArea, WindowOptions, div, img, point,
    prelude::FluentBuilder as _, px, relative, rems, size,
};
use gpui_component::{
    ActiveTheme, Disableable, ElementExt, Icon, Root, Sizable, Size,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem},
    resizable::{ResizableState, h_resizable, resizable_panel, v_resizable},
    spinner::Spinner,
    tag::Tag,
};
use std::{
    cell::Cell,
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, OnceLock},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

mod about;
mod agent_display;
mod agent_lifecycle;
mod ai_history_mapping;
mod ai_memory_actions;
mod ai_runtime_status;
mod app_events;
mod app_helpers;
mod app_lifecycle;
mod app_render;
mod app_select;
mod app_state;
mod file_actions;
mod formatting;
pub(crate) mod macos_window;
pub(crate) mod native_menu;
mod project_actions;
mod project_column;
mod project_column_actions;
mod project_editor;
mod runtime_actions;
mod scroll_compat;
mod settings;
mod settings_actions;
mod shell_utils;
mod shortcuts;
mod sidebars;
mod ssh_remote_actions;
mod status_bar;
mod task_column;
mod terminal_actions;
mod terminal_state;
mod terminal_worktree_actions;
#[cfg(test)]
mod tests;
mod types;
mod ui_helpers;
mod ui_invalidation;
mod window_actions;
mod window_shell;
mod work_scheduler;
mod workspace;
mod workspace_shared;
mod workspace_stats;
mod workspace_terminal;
mod workspace_toolbar;
mod workspace_views;
mod worktree_creator;

pub use self::app_state::CoduxApp;
pub(crate) use self::app_state::{active_settings_snapshot, set_active_settings_snapshot};

pub(crate) const MAIN_WINDOW_DEFAULT_WIDTH: f32 = 1280.0;
pub(crate) const MAIN_WINDOW_DEFAULT_HEIGHT: f32 = 820.0;
pub(crate) const MAIN_WINDOW_MIN_WIDTH: f32 = 1240.0;
pub(crate) const MAIN_WINDOW_MIN_HEIGHT: f32 = 640.0;
pub(crate) const PROJECT_COLUMN_COLLAPSED_WIDTH: f32 = 80.0;
pub(crate) const PROJECT_COLUMN_EXPANDED_WIDTH: f32 = 232.0;
pub(crate) const TASK_COLUMN_FIXED_WIDTH: f32 = 240.0;
pub(crate) const ASSISTANT_PANEL_WIDTH: f32 = 320.0;

use self::{
    ai_history_mapping::{
        ai_history_should_replace, ai_history_summary_from_project_state,
        ai_history_summary_from_state_or_status, ai_history_worktree_request,
        ai_session_restore_command,
        normalized_ai_history_snapshot_to_summary,
        normalized_global_ai_history_snapshot_to_summary,
    },
    app_events::{
        ChildWindowUpdateKind, current_child_window_update_event, current_settings_update_event,
        publish_child_window_update, publish_settings_update, publish_statistics_settings_update,
    },
    app_helpers::{
        PROJECT_BADGE_COLORS, defer_codux_app_update,
        generated_project_child_name,
        join_relative_child_path, plural,
        project_badge_text_from_name, reordered_ids,
    },
    app_state::{
        PendingTerminalClose,
        ProjectEnvironmentVariableDraft, ProjectSwitchLoad, ProjectSwitchPrimaryLoad,
        ProjectSwitchTaskLoad, ProjectSwitchTerminalLoad, RuntimeActivityTickResult,
        RuntimeScheduledRefresh, TerminalCloseTarget, WorktreeScopeKey, WorktreeSidebarLoad, WorktreeSwitchLoad, app_now_seconds,
        current_worktree_scope_key, project_environment_variable_drafts,
        settings_with_active_restart_locked_values,
        worktree_summary_has_rows, worktree_terminal_storage_key,
    },
    formatting::compact_number,
    project_column::{ProjectColumnView, ProjectListState},
    scroll_compat::{ScrollableElement, codux_uniform_list},
    settings::SettingsPane,
    shell_utils::{shell_quote, terminal_command_text},
    shortcuts::{shortcut_display_from_keystroke, shortcut_matches},
    sidebars::{
        AssistantPanel, ClipboardFilePayload, FileSidebarView,
        clipboard_file_payload, current_directory_suffix, file_directory_option,
        parent_relative_directory,
    },
    status_bar::StatusBarView,
    task_column::{
        TaskColumnHeaderView, TaskColumnView, TaskSessionDrag, TaskSessionListView,
        TaskTerminalListView, TaskWorktreeListView,
    },
    terminal_state::{
        SpawnTerminalTabsInput, TerminalSplitDirection, TerminalSplitScope,
        collapsed_terminal_slots_from_layout, normalize_terminal_restore_state,
        prepare_memory_launch_artifacts, refresh_terminal_pane_config,
        restore_terminal_tabs_skeleton, spawn_terminal_tabs, terminal_config_for_settings,
        terminal_id_belongs_to_owner, terminal_launch_context, terminal_layout_is_foreign_to_owner,
        terminal_pane_summary, terminal_pane_terminal_id, terminal_panes_are_foreign_to_owner,
        terminal_pty_config_for_terminal_id, terminal_restore_plan_for_language,
        terminal_split_tree_equal, terminal_split_tree_for_panes, terminal_split_tree_insert_pane,
        terminal_split_tree_insert_pane_root,
        terminal_split_tree_remove_pane, terminal_split_tree_update_ratios,
        terminal_split_tree_with_restored_location, terminal_top_grid_for_panes,
        terminal_top_ratios_for_panes, terminal_top_ratios_from_grid, top_terminal_id,
    },
    types::*,
    ui_helpers::{
        column_header, dialog_button_label, dialog_cancel_button,
        dialog_footer_bar, dialog_primary_button, empty_label,
        header_icon_button_loading, window_close_control,
    },
    ui_invalidation::UiRegion,
    window_shell::child_window_shell,
    work_scheduler::ScheduledWorkPolicy,
    workspace_views::{
        WorkspaceColumnView, terminal_ai_titles_by_terminal_id, terminal_pane_display_title,
    },
};

use super::*;

mod ai;
mod files;
mod git;

use ai::ai_stats_sidebar;
pub(in crate::app) use ai::{MemoryManagerWindowInput, memory_manager_window_workspace};
pub(in crate::app) use files::{
    ClipboardFilePayload, FileSidebarKeyAction, FileTreeRowsInput, clipboard_file_payload,
    file_tree_rows,
};
pub(in crate::app) use files::{FileTreeRow, file_section};
pub(in crate::app) use git::{GitSectionInput, git_section};

pub(in crate::app) use files::{
    current_directory_suffix, file_directory_option, parent_relative_directory,
};
pub(in crate::app) use git::{
    GitFilesPanelView, GitHistoryPanelView, GitReviewDerivedRows, GitSidebarLabels,
    build_git_review_derived_rows, git_clone_window_workspace, git_credentials_window_workspace,
    git_diff_window_workspace, git_review_file_list, git_review_workspace,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AssistantPanel {
    AIStats,
    FileManager,
    Git,
}

#[derive(Clone, PartialEq)]
pub(in crate::app) struct AIStatsSidebarSnapshot {
    language: String,
    stats_fingerprint: u64,
    refreshing: bool,
}

pub(in crate::app) struct AIStatsSidebarView {
    app_entity: gpui::Entity<CoduxApp>,
    snapshot: AIStatsSidebarSnapshot,
}

impl AIStatsSidebarView {
    fn set_snapshot(&mut self, snapshot: AIStatsSidebarSnapshot, cx: &mut Context<Self>) {
        if self.snapshot == snapshot {
            return;
        }
        self.snapshot = snapshot;
        cx.notify();
    }
}

impl Render for AIStatsSidebarView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app_entity = self.app_entity.clone();
        app_entity.update(cx, |app, cx| {
            ai_stats_sidebar(
                &app.state.ai_history_stats,
                &app.state.settings.language,
                app.ai_history_refreshing,
                cx,
            )
            .into_any_element()
        })
    }
}

impl CoduxApp {
    pub(in crate::app) fn ai_stats_sidebar_view(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Entity<AIStatsSidebarView> {
        let snapshot = self.ai_stats_sidebar_snapshot();
        if let Some(view) = &self.ai_stats_sidebar_view {
            view.update(cx, |view, cx| view.set_snapshot(snapshot, cx));
            return view.clone();
        }
        let app_entity = cx.entity();
        let view = cx.new(|_| AIStatsSidebarView {
            app_entity,
            snapshot,
        });
        self.ai_stats_sidebar_view = Some(view.clone());
        view
    }

    fn ai_stats_sidebar_snapshot(&self) -> AIStatsSidebarSnapshot {
        AIStatsSidebarSnapshot {
            language: self.state.settings.language.clone(),
            stats_fingerprint: ai_history_stats_fingerprint(&self.state.ai_history_stats),
            refreshing: self.ai_history_refreshing,
        }
    }
}

#[derive(Clone, PartialEq)]
pub(in crate::app) struct GitSidebarSnapshot {
    git_fingerprint: u64,
    interaction_fingerprint: u64,
}

pub(in crate::app) struct GitSidebarView {
    app_entity: gpui::Entity<CoduxApp>,
    snapshot: GitSidebarSnapshot,
}

impl GitSidebarView {
    fn set_snapshot(&mut self, snapshot: GitSidebarSnapshot, cx: &mut Context<Self>) {
        if self.snapshot == snapshot {
            return;
        }
        self.snapshot = snapshot;
        cx.notify();
    }
}

impl Render for GitSidebarView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app_entity = self.app_entity.clone();
        app_entity.update(cx, |app, cx| {
            let files_panel_view = app.git_files_panel_view(cx);
            let history_panel_view = app.git_history_panel_view(cx);
            git_section(
                GitSectionInput {
                    git: &app.state.git,
                    default_push_remote: app
                        .state
                        .selected_project
                        .as_ref()
                        .and_then(|project| project.git_default_push_remote_name.as_deref()),
                    language: &app.state.settings.language,
                    running_operation: app.git_running_operation.as_ref(),
                    commit_message: &app.git_commit_message,
                    commit_message_revision: app.git_commit_message_revision,
                    files_panel_view,
                    history_panel_view,
                },
                window,
                cx,
            )
            .into_any_element()
        })
    }
}

impl CoduxApp {
    pub(in crate::app) fn git_sidebar_view(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Entity<GitSidebarView> {
        let snapshot = self.git_sidebar_snapshot();
        if let Some(view) = &self.git_sidebar_view {
            view.update(cx, |view, cx| view.set_snapshot(snapshot, cx));
            return view.clone();
        }
        let app_entity = cx.entity();
        let view = cx.new(|_| GitSidebarView {
            app_entity,
            snapshot,
        });
        self.git_sidebar_view = Some(view.clone());
        view
    }

    fn git_sidebar_snapshot(&self) -> GitSidebarSnapshot {
        GitSidebarSnapshot {
            git_fingerprint: git_fingerprint(&self.state.git),
            interaction_fingerprint: git_interaction_fingerprint(self),
        }
    }
}

fn hash_sidebar_value<T: std::hash::Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(value, &mut hasher);
    std::hash::Hasher::finish(&hasher)
}

fn combine_sidebar_hashes(parts: &[u64]) -> u64 {
    hash_sidebar_value(parts)
}

fn f64_bits(value: f64) -> u64 {
    value.to_bits()
}

fn ai_history_stats_fingerprint(stats: &codux_runtime::ai_history::AIHistoryStatsView) -> u64 {
    combine_sidebar_hashes(&[
        hash_sidebar_value(&(stats.project_total_tokens, stats.today_total_tokens)),
        hash_sidebar_value(
            &stats
                .current_sessions
                .iter()
                .map(|session| {
                    (
                        session.tool.clone(),
                        session.model.clone(),
                        session.total_tokens,
                    )
                })
                .collect::<Vec<_>>(),
        ),
        hash_sidebar_value(
            &stats
                .today_buckets
                .iter()
                .map(|bucket| {
                    (
                        f64_bits(bucket.start),
                        f64_bits(bucket.end),
                        bucket.value,
                        bucket.request_count,
                        bucket.ratio.to_bits(),
                        bucket.opacity.to_bits(),
                    )
                })
                .collect::<Vec<_>>(),
        ),
        hash_sidebar_value(
            &stats
                .heatmap
                .iter()
                .map(|cell| {
                    (
                        f64_bits(cell.day),
                        cell.value,
                        cell.request_count,
                        cell.is_known,
                        cell.opacity.to_bits(),
                    )
                })
                .collect::<Vec<_>>(),
        ),
        hash_sidebar_value(&rank_row_fingerprints(&stats.tool_rows)),
        hash_sidebar_value(&rank_row_fingerprints(&stats.model_rows)),
    ])
}

fn rank_row_fingerprints(
    items: &[codux_runtime::ai_history::AIHistoryRankRow],
) -> Vec<(String, i64, u32)> {
    items
        .iter()
        .map(|item| (item.label.clone(), item.value, item.percent.to_bits()))
        .collect()
}

fn git_fingerprint(git: &GitSummary) -> u64 {
    combine_sidebar_hashes(&[
        hash_sidebar_value(&(
            git.branch.clone(),
            git.upstream.clone(),
            git.ahead,
            git.behind,
            git.head_pushed,
            git.staged,
            git.unstaged,
            git.untracked,
            git.is_repository,
            git.error.clone(),
        )),
        hash_sidebar_value(
            &git.changed_files
                .iter()
                .map(git_file_status_fingerprint)
                .collect::<Vec<_>>(),
        ),
        hash_sidebar_value(
            &git.branches
                .iter()
                .map(|branch| (branch.name.clone(), branch.is_current))
                .collect::<Vec<_>>(),
        ),
        hash_sidebar_value(&git.remote_branches),
        hash_sidebar_value(
            &git.remotes
                .iter()
                .map(|remote| (remote.name.clone(), remote.url.clone()))
                .collect::<Vec<_>>(),
        ),
        hash_sidebar_value(
            &git.commits
                .iter()
                .map(|commit| {
                    (
                        commit.hash.clone(),
                        commit.title.clone(),
                        commit.relative_time.clone(),
                        commit.decorations.clone(),
                        commit.graph_prefix.clone(),
                        commit.author.clone(),
                    )
                })
                .collect::<Vec<_>>(),
        ),
    ])
}

fn git_file_status_fingerprint(status: &GitFileStatus) -> (String, String, String) {
    (
        status.path.clone(),
        status.index_status.clone(),
        status.worktree_status.clone(),
    )
}

fn sorted_strings(values: &HashSet<String>) -> Vec<String> {
    let mut values = values.iter().cloned().collect::<Vec<_>>();
    values.sort();
    values
}

fn git_interaction_fingerprint(app: &CoduxApp) -> u64 {
    let mut tree_children = app
        .git_tree_children
        .iter()
        .map(|(path, entries)| {
            (
                path.clone(),
                entries
                    .iter()
                    .map(git_file_status_fingerprint)
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    tree_children.sort_by(|left, right| left.0.cmp(&right.0));

    combine_sidebar_hashes(&[
        hash_sidebar_value(&sorted_strings(&app.git_expanded_sections)),
        hash_sidebar_value(&sorted_strings(&app.git_expanded_dirs)),
        hash_sidebar_value(&tree_children),
        hash_sidebar_value(&(
            app.selected_git_file.clone(),
            sorted_strings(&app.selected_git_files),
            app.selected_git_branch.clone(),
            app.state
                .selected_project
                .as_ref()
                .and_then(|project| project.git_default_push_remote_name.clone()),
            app.git_clone_remote_url.clone(),
            app.state.settings.language.clone(),
        )),
        hash_sidebar_value(&(
            app.git_running_operation
                .as_ref()
                .map(|operation| (operation.label.clone(), operation.cancellable)),
            app.git_commit_message.clone(),
            app.git_commit_message_revision,
        )),
    ])
}

impl CoduxApp {
    pub(in crate::app) fn file_sidebar_view(
        &mut self,
        cx: &mut Context<Self>,
    ) -> gpui::Entity<FileSidebarView> {
        let snapshot = self.file_sidebar_snapshot();

        if let Some(view) = &self.file_sidebar_view {
            view.update(cx, |view, cx| view.set_snapshot(snapshot, cx));
            return view.clone();
        }

        let app_entity = cx.entity();
        let scroll_handle = self.file_tree_scroll_handle.clone();
        let view = cx.new(|cx| FileSidebarView {
            app_entity: app_entity.clone(),
            focus_handle: cx.focus_handle(),
            snapshot,
            scroll_handle,
        });
        self.file_sidebar_view = Some(view.clone());
        view
    }

    fn file_sidebar_snapshot(&self) -> FileSidebarSnapshot {
        let files_fingerprint = files_fingerprint(&self.state.files);
        let tree_fingerprint = file_tree_children_fingerprint(&self.file_tree_children);
        let selection_fingerprint = hash_sidebar_value(&(
            self.selected_file_entry.clone(),
            sorted_strings(&self.selected_file_entries),
        ));
        let draft_fingerprint = hash_sidebar_value(&(
            file_name_draft_kind_key(self.file_name_draft_kind),
            self.file_name_draft_target.clone(),
            self.file_name_draft_parent.clone(),
            self.file_name_draft_value.clone(),
            self.file_name_draft_select_all,
        ));
        let rows = Rc::new(file_tree_rows(FileTreeRowsInput {
            files: &self.state.files,
            tree_children: &self.file_tree_children,
            expanded_dirs: &self.file_tree_expanded_dirs,
            selected_entry: self.selected_file_entry.as_deref(),
            selected_entries: &self.selected_file_entries,
            draft_kind: self.file_name_draft_kind,
            draft_target: self.file_name_draft_target.as_deref(),
            draft_parent: self.file_name_draft_parent.as_deref(),
            draft_value: &self.file_name_draft_value,
            depth: 0,
        }));

        FileSidebarSnapshot {
            files_empty: self.state.files.is_empty(),
            rows,
            language: self.state.settings.language.clone(),
            refreshing: self.file_panel_refreshing,
            draft_kind: self.file_name_draft_kind,
            draft_parent: self.file_name_draft_parent.clone(),
            draft_value: self.file_name_draft_value.clone(),
            draft_select_all: self.file_name_draft_select_all,
            fingerprint: combine_sidebar_hashes(&[
                files_fingerprint,
                tree_fingerprint,
                hash_sidebar_value(&sorted_strings(&self.file_tree_expanded_dirs)),
                hash_sidebar_value(&self.file_directory),
                selection_fingerprint,
                draft_fingerprint,
                hash_sidebar_value(&self.file_panel_refreshing),
                hash_sidebar_value(&self.state.settings.language),
            ]),
        }
    }
}

#[derive(Clone)]
pub(in crate::app) struct FileSidebarSnapshot {
    files_empty: bool,
    rows: Rc<Vec<FileTreeRow>>,
    language: String,
    refreshing: bool,
    draft_kind: Option<FileNameDraftKind>,
    draft_parent: Option<String>,
    draft_value: String,
    draft_select_all: bool,
    fingerprint: u64,
}

impl PartialEq for FileSidebarSnapshot {
    fn eq(&self, other: &Self) -> bool {
        self.fingerprint == other.fingerprint
    }
}

pub(in crate::app) struct FileSidebarView {
    app_entity: gpui::Entity<CoduxApp>,
    focus_handle: FocusHandle,
    snapshot: FileSidebarSnapshot,
    scroll_handle: UniformListScrollHandle,
}

impl FileSidebarView {
    pub(in crate::app) fn focus_handle(&self) -> FocusHandle {
        self.focus_handle.clone()
    }

    fn set_snapshot(&mut self, snapshot: FileSidebarSnapshot, cx: &mut Context<Self>) {
        if self.snapshot == snapshot {
            return;
        }
        self.snapshot = snapshot;
        cx.notify();
    }

    fn defer_app_update(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        update: impl FnOnce(&mut CoduxApp, &mut Window, &mut Context<CoduxApp>) + 'static,
    ) {
        defer_codux_app_update(self.app_entity.clone(), window, cx, update);
    }
}

impl Render for FileSidebarView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let snapshot = self.snapshot.clone();
        file_section(
            self.app_entity.clone(),
            self.focus_handle.clone(),
            snapshot,
            self.scroll_handle.clone(),
            window,
            cx,
        )
        .into_any_element()
    }
}

fn files_fingerprint(files: &[FileEntry]) -> u64 {
    hash_sidebar_value(&files.iter().map(file_entry_fingerprint).collect::<Vec<_>>())
}

fn file_tree_children_fingerprint(tree_children: &HashMap<String, Vec<FileEntry>>) -> u64 {
    let mut children = tree_children
        .iter()
        .map(|(path, entries)| {
            (
                path.clone(),
                entries
                    .iter()
                    .map(file_entry_fingerprint)
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    children.sort_by(|left, right| left.0.cmp(&right.0));
    hash_sidebar_value(&children)
}

fn file_entry_fingerprint(entry: &FileEntry) -> (String, String, u64) {
    let kind = match entry.kind {
        FileKind::Directory => "directory",
        FileKind::File => "file",
    };
    (entry.relative_path.clone(), kind.to_string(), entry.size)
}

fn file_name_draft_kind_key(kind: Option<FileNameDraftKind>) -> &'static str {
    match kind {
        Some(FileNameDraftKind::CreateFile) => "create_file",
        Some(FileNameDraftKind::CreateDirectory) => "create_directory",
        Some(FileNameDraftKind::Rename) => "rename",
        None => "none",
    }
}

fn assistant_panel_header(
    title: impl Into<SharedString>,
    icon: HeroIconName,
    action: impl IntoElement,
) -> impl IntoElement {
    let title = title.into();
    div()
        .h(px(44.0))
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(color(theme::BORDER_SOFT).opacity(0.5))
        .child(
            div()
                .flex()
                .items_center()
                .child(
                    Icon::new(icon)
                        .size_4()
                        .text_color(color(theme::TEXT_MUTED)),
                )
                .child(
                    div()
                        .ml(px(8.0))
                        .text_size(rems(0.875))
                        .line_height(rems(1.125))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color(theme::TEXT))
                        .child(title),
                ),
        )
        .child(action)
}

fn ai_stats_surface(cx: &mut Context<CoduxApp>) -> gpui::Hsla {
    // Cards sit a blended step above the panel they live on (the sidebar) — a
    // solid lighter/darker tone with the panel opacity inherited, so they read
    // as raised tiles rather than a darker translucent patch.
    theme::vibrancy_raised(cx.theme().sidebar)
}

fn ai_stats_track_surface(cx: &mut Context<CoduxApp>) -> gpui::Hsla {
    cx.theme().secondary_hover
}

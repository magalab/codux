use crate::terminal::TerminalPane;
use codux_runtime::project_store::ProjectRuntimeTarget;

/// What the file-picker sub-window selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum FilePickerMode {
    /// Pick a directory (only folders are choosable; files are hidden).
    OpenFolder,
    /// Pick an existing file (folders navigate, files are choosable). Built into
    /// the picker and ready; wire a caller (e.g. an "Open file…" action) to use it.
    #[allow(dead_code)]
    OpenFile,
    /// Choose a directory + type a filename (Save As). Built and ready; wire a
    /// caller (e.g. a "Save as…" action) to use it.
    #[allow(dead_code)]
    Save,
}

/// Where the picker's chosen path is delivered when confirmed. Extensible: add a
/// variant per call site, handled in `apply_file_picker_result`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) enum FilePickerTarget {
    /// The project-editor window's directory field (add/edit a project).
    ProjectEditorPath,
    /// "Save as…" from the file sidebar: copy `source_path` to the chosen
    /// destination on `device_id` (the project's host, or local).
    SaveFileAs {
        source_path: String,
        runtime_target: ProjectRuntimeTarget,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum AppWindowMode {
    Main,
    About,
    GitClone,
    GitCredentials,
    GitDiff,

    Settings,
    ProjectEditor,
    WorktreeCreator,
    FilePicker,
}

pub(in crate::app) struct TerminalTab {
    pub(in crate::app) id: usize,
    pub(in crate::app) label: String,
    pub(in crate::app) terminal_id: Option<String>,
    pub(in crate::app) panes: Vec<TerminalPaneSlot>,
}

pub(in crate::app) struct TerminalPaneSlot {
    pub(in crate::app) title: String,
    pub(in crate::app) terminal_id: Option<String>,
    pub(in crate::app) pane: Option<TerminalPane>,
    pub(in crate::app) restored_output_bytes: usize,
    pub(in crate::app) restored_output_tail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct TerminalTabPlan {
    pub(in crate::app) terminal_id: Option<String>,
    pub(in crate::app) label: String,
    pub(in crate::app) panes: Vec<TerminalPanePlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct TerminalPanePlan {
    pub(in crate::app) terminal_id: Option<String>,
    pub(in crate::app) title: String,
    pub(in crate::app) restored_output_bytes: usize,
    pub(in crate::app) restored_output_tail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct TerminalRestorePlan {
    pub(in crate::app) tabs: Vec<TerminalTabPlan>,
    pub(in crate::app) active_index: usize,
    pub(in crate::app) active_terminal_id: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::app) enum WorkspaceView {
    Terminal,
    Review,
    Stats,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::app) enum StatsTimeRange {
    Today,
    SevenDays,
    ThirtyDays,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum FileNameDraftKind {
    CreateFile,
    CreateDirectory,
    Rename,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct GitRunningOperation {
    pub(in crate::app) label: String,
    pub(in crate::app) cancellable: bool,
}

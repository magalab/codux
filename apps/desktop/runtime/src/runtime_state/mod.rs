use crate::{
    ai_history::{
        AIGlobalHistorySummary, AIHistoryCurrentSessionView,
        AIHistoryService, AIHistoryStatsView, AIHistorySummary, AISessionDetail,
        AISessionForkRequest, AISessionForkResult,
    },
    ai_history_indexer::{AIHistoryEvent, AIHistoryIndexer, AIHistoryProjectState},
    ai_history_normalized::{
        AIGlobalHistorySnapshot, AIHistoryProjectRequest, index_global_history_fresh_at,
        indexed_sessions_since_at, load_indexed_global_history_at, normalized_history_path,
    },
    ai_runtime::{
        AIRuntimeBridge, AIRuntimeBridgeSnapshot, AIRuntimeContextSnapshot, AIRuntimeProbeRequest,
        AIRuntimeStateSnapshot, AIRuntimeSupervisorEvent,
    },
    ai_runtime_state::{AIRuntimeStateService, AIRuntimeStateSummary},
    app_info::{
        AppAboutMetadata, AppDiagnosticsSnapshot, DiagnosticsExportRequest,
        DiagnosticsExportResult, UpdateInstallResult,
    },
    dialog::{
        LocalizedAlertDialogRequest, LocalizedConfirmDialogRequest, LocalizedOpenDialogRequest,
        LocalizedSaveDialogRequest,
    },
    file_editor_layout::{FileEditorLayoutService, FileEditorLayoutSummary, FileEditorTabSummary},
    files::{
        FileChangeEvent, FileExternalCopyRequest, FileWatchManager, FileWatchRegistration,
        FilesService,
    },
    git,
    i18n::{self, I18nBundle},
    llm::{self, LLMCompletionRequest, LLMCompletionResponse, LLMProviderTestResult},
    memory::{
        MemoryEnqueueResult, MemoryExtractionEnqueueResult, MemoryExtractionStatusSnapshot,
        MemoryManagementRequest, MemoryManagementSnapshot, MemoryManagerSnapshot,
        MemoryManagerSnapshotRequest, MemoryProjectMigrationRequest, MemoryProjectProfile,
        MemoryProjectProfileRefreshResult, MemoryService, MemorySummary, MemorySummaryRow,
        MemorySummaryUpdateRequest,
    },
    notification::{
        NotificationDispatchRequest, NotificationDispatchResult, NotificationService,
        NotificationSummary,
    },
    project_activity::{ProjectActivityCoordinator, ProjectActivityEvent, ProjectActivitySnapshot},
    project_store::{
        ProjectCloseRequest, ProjectCreateRequest, ProjectDefaultPushRemoteRequest,
        ProjectListSnapshot, ProjectMoveDirection, ProjectReorderRequest, ProjectRuntimeTarget,
        ProjectSelectWorktreeRequest, ProjectStore, ProjectUpdateRequest, TerminalLayoutRecord,
        TerminalLayoutsSnapshot,
    },
    remote::{
        RemoteHostEvent, RemoteHostRuntime, RemotePairingInfo, RemotePairingPollResult,
        RemoteService, RemoteSummary,
    },
    runtime_activity::{RuntimeActivityService, RuntimeActivitySummary},
    runtime_bridge::RuntimeInventory,
    runtime_event::{RuntimeEventService, RuntimeEventSummary},
    runtime_paths,
    settings::{
        AppSettings, AppSettingsStore, SettingsService, SettingsSummary,
        sync_process_locale_preference,
    },
    terminal_layout::{TerminalLayoutService, TerminalLayoutSummary},
    terminal_pty::TerminalManager,
    terminal_runtime::TerminalRuntimeSummary,
    tool_permissions::{ToolPermissionsService, ToolPermissionsSummary},
    update::{UpdateService, UpdateStatus, UpdateSummary},
    worktree::{
        WorktreeCreateRequest, WorktreeInfo, WorktreeMergeRequest, WorktreeRemoveRequest,
        WorktreeService, WorktreeSnapshot, WorktreeSummary,
    },
};
use codux_terminal_core::{
    RuntimeModel, RuntimeProject, RuntimeWorktree, RuntimeWorktreeState, runtime_scope_key,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
};

include!("types.rs");
include!("service_bootstrap.rs");
include!("service_lifecycle.rs");
include!("service_files.rs");
include!("service_git_watch.rs");
include!("service_activity.rs");
include!("service_ai_history.rs");
include!("service_ai_runtime.rs");
include!("service_core_tests.rs");
include!("service_git_files.rs");
include!("service_ai_memory.rs");
include!("service_ssh_worktree.rs");
include!("service_system.rs");
include!("service_remote_controller.rs");
include!("service_hosted_runtime.rs");
include!("service_projects_settings.rs");
include!("state.rs");
include!("loaders.rs");

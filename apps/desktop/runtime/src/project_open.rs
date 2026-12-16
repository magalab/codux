use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectOpenApplicationSummary {
    pub id: String,
    pub label: String,
    pub category: String,
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CustomOpenApplication {
    pub id: String,
    pub label: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectOpenApplicationRequest {
    pub project_path: String,
    pub application_id: String,
}

struct ProjectOpenApplicationSpec {
    id: &'static str,
    label: &'static str,
    category: &'static str,
    bundle_ids: &'static [&'static str],
    #[cfg(not(target_os = "macos"))]
    commands: &'static [&'static str],
}

#[cfg(target_os = "macos")]
macro_rules! project_open_application_spec {
    ($id:expr, $label:expr, $category:expr, $bundle_ids:expr, $commands:expr) => {
        ProjectOpenApplicationSpec {
            id: $id,
            label: $label,
            category: $category,
            bundle_ids: $bundle_ids,
        }
    };
}

#[cfg(not(target_os = "macos"))]
macro_rules! project_open_application_spec {
    ($id:expr, $label:expr, $category:expr, $bundle_ids:expr, $commands:expr) => {
        ProjectOpenApplicationSpec {
            id: $id,
            label: $label,
            category: $category,
            bundle_ids: $bundle_ids,
            commands: $commands,
        }
    };
}

const PROJECT_OPEN_APPLICATIONS: &[ProjectOpenApplicationSpec] = &[
    project_open_application_spec!(
        "terminal",
        "Terminal",
        "primary",
        &["com.apple.Terminal"],
        &[
            "x-terminal-emulator",
            "gnome-terminal",
            "konsole",
            "xfce4-terminal"
        ]
    ),
];

pub fn project_open_applications() -> Vec<ProjectOpenApplicationSummary> {
    project_open_applications_with_custom(&[])
}

pub fn project_open_applications_with_custom(
    custom: &[CustomOpenApplication],
) -> Vec<ProjectOpenApplicationSummary> {
    let mut items: Vec<ProjectOpenApplicationSummary> = PROJECT_OPEN_APPLICATIONS
        .iter()
        .map(|spec| ProjectOpenApplicationSummary {
            id: spec.id.to_string(),
            label: spec.label.to_string(),
            category: spec.category.to_string(),
            installed: project_open_application_installed(spec),
        })
        .collect();

    for app in custom {
        let id = app.id.trim();
        let label = app.label.trim();
        let path = app.path.trim();
        if id.is_empty() || label.is_empty() || path.is_empty() {
            continue;
        }
        items.push(ProjectOpenApplicationSummary {
            id: id.to_string(),
            label: label.to_string(),
            category: "custom".to_string(),
            installed: custom_open_application_installed(path),
        });
    }

    items
}

pub fn project_open_in_application(request: ProjectOpenApplicationRequest) -> Result<(), String> {
    project_open_in_application_with_custom(request, &[])
}

pub fn project_open_in_application_with_custom(
    request: ProjectOpenApplicationRequest,
    custom: &[CustomOpenApplication],
) -> Result<(), String> {
    let path = PathBuf::from(request.project_path.trim());
    if !path.is_dir() {
        return Err("Project path does not exist.".to_string());
    }

    if let Some(custom_app) = custom.iter().find(|item| item.id == request.application_id) {
        return open_project_path_in_custom_application(&path, custom_app);
    }

    let spec = PROJECT_OPEN_APPLICATIONS
        .iter()
        .find(|item| item.id == request.application_id)
        .ok_or_else(|| "Unsupported application.".to_string())?;

    open_project_path_in_application(&path, spec)
}

pub fn derive_custom_application_label(app_path: &str) -> String {
    let trimmed = app_path.trim().trim_end_matches(['/', '\\']);
    let file_name = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    for suffix in [".app", ".APP", ".exe", ".EXE", ".cmd", ".CMD", ".bat", ".BAT"] {
        if let Some(stripped) = file_name.strip_suffix(suffix)
            && !stripped.is_empty()
        {
            return stripped.to_string();
        }
    }
    file_name.to_string()
}

fn custom_open_application_installed(app_path: &str) -> bool {
    let path = Path::new(app_path);
    if path.exists() {
        return true;
    }
    #[cfg(not(target_os = "macos"))]
    {
        return command_in_path(app_path);
    }
    #[cfg(target_os = "macos")]
    {
        false
    }
}

fn open_project_path_in_custom_application(
    project_path: &Path,
    app: &CustomOpenApplication,
) -> Result<(), String> {
    let app_path = app.path.trim();
    if app_path.is_empty() {
        return Err(format!("{} path is empty.", app.label));
    }
    let is_alacritty = derive_custom_application_label(app_path).eq_ignore_ascii_case("alacritty");

    #[cfg(target_os = "macos")]
    {
        let mut command = Command::new("open");
        if is_alacritty {
            command.args([
                "-n",
                "-a",
                app_path,
                "--args",
                "--working-directory",
                &project_path.display().to_string(),
            ]);
        } else {
            command.args(["-a", app_path, &project_path.display().to_string()]);
        }
        command.spawn().map(|_| ()).map_err(|error| error.to_string())
    }

    #[cfg(not(target_os = "macos"))]
    {
        let mut launch = Command::new(app_path);
        if is_alacritty {
            launch.arg("--working-directory").arg(project_path);
        } else {
            launch.arg(project_path);
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            launch.creation_flags(CREATE_NO_WINDOW);
        }
        launch
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}

pub fn project_reveal_in_file_manager(project_path: &str) -> Result<(), String> {
    let path = PathBuf::from(project_path.trim());
    if !path.exists() {
        return Err("Project path does not exist.".to_string());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&path)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    #[cfg(target_os = "windows")]
    {
        return Command::new("explorer")
            .arg(&path)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string());
    }

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}

#[cfg(target_os = "macos")]
fn project_open_application_url(spec: &ProjectOpenApplicationSpec) -> Option<String> {
    spec.bundle_ids.iter().find_map(|bundle_id| {
        Command::new("mdfind")
            .arg(format!("kMDItemCFBundleIdentifier == '{bundle_id}'"))
            .output()
            .ok()
            .and_then(|output| {
                if !output.status.success() {
                    return None;
                }
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .map(str::trim)
                    .find(|line| !line.is_empty())
                    .map(ToOwned::to_owned)
            })
    })
}

fn project_open_application_installed(spec: &ProjectOpenApplicationSpec) -> bool {
    #[cfg(target_os = "macos")]
    {
        project_open_application_url(spec).is_some()
    }

    #[cfg(not(target_os = "macos"))]
    {
        spec.commands.iter().any(|command| command_in_path(command))
    }
}

fn open_project_path_in_application(
    path: &Path,
    spec: &ProjectOpenApplicationSpec,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        for bundle_id in spec.bundle_ids {
            if Command::new("open")
                .args(["-b", bundle_id, &path.display().to_string()])
                .status()
                .map(|status| status.success())
                .unwrap_or(false)
            {
                return Ok(());
            }
        }

        Err(format!("{} not found.", spec.label))
    }

    #[cfg(not(target_os = "macos"))]
    {
        for command in spec.commands {
            if command_in_path(command) {
                let mut launch = Command::new(command);
                launch.arg(path);
                // Editor CLI launchers are console stubs (`code.cmd`) on Windows; hide their transient console.
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                    launch.creation_flags(CREATE_NO_WINDOW);
                }
                return launch
                    .spawn()
                    .map(|_| ())
                    .map_err(|error| error.to_string());
            }
        }

        Err(format!("{} not found.", spec.label))
    }
}

#[cfg(not(target_os = "macos"))]
fn command_in_path(command: &str) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).any(|dir| {
        let candidate = dir.join(command);
        if candidate.is_file() {
            return true;
        }

        #[cfg(target_os = "windows")]
        {
            return ["exe", "cmd", "bat"]
                .iter()
                .any(|extension| dir.join(format!("{command}.{extension}")).is_file());
        }

        #[cfg(not(target_os = "windows"))]
        false
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_open_applications_defaults_to_system_terminal() {
        let ids = PROJECT_OPEN_APPLICATIONS
            .iter()
            .map(|app| app.id)
            .collect::<Vec<_>>();

        assert_eq!(ids, vec!["terminal"]);
    }

    #[test]
    fn custom_open_applications_derive_label_and_merge_into_list() {
        assert_eq!(
            derive_custom_application_label("/Applications/CotEditor.app"),
            "CotEditor"
        );
        assert_eq!(
            derive_custom_application_label("C:\\Tools\\MyEditor.exe"),
            "MyEditor"
        );

        let dir = std::env::temp_dir();
        let custom = vec![CustomOpenApplication {
            id: "custom:test".to_string(),
            label: "MyTool".to_string(),
            path: dir.display().to_string(),
        }];
        let merged = project_open_applications_with_custom(&custom);
        let found = merged
            .iter()
            .find(|item| item.id == "custom:test")
            .expect("custom app should be included");
        assert_eq!(found.label, "MyTool");
        assert_eq!(found.category, "custom");
        assert!(found.installed);
    }
}

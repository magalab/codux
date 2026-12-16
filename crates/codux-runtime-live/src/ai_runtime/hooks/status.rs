use crate::ai_runtime::bridge::{AIRuntimeHookConfigStatus, AIRuntimeToolHookConfigStatus};
use std::path::Path;

pub fn hook_config_status(wrapper_dir: &Path) -> AIRuntimeHookConfigStatus {
    hook_config_status_in(wrapper_dir)
}

pub fn hook_config_status_in(wrapper_dir: &Path) -> AIRuntimeHookConfigStatus {
    let opencode = opencode_hook_config_status(&wrapper_dir.join("opencode-config"));

    AIRuntimeHookConfigStatus {
        codex: AIRuntimeToolHookConfigStatus::default(),
        claude: AIRuntimeToolHookConfigStatus::default(),
        opencode,
        mimo: AIRuntimeToolHookConfigStatus::default(),
        kiro: AIRuntimeToolHookConfigStatus::default(),
        codewhale: AIRuntimeToolHookConfigStatus::default(),
        kimi: AIRuntimeToolHookConfigStatus::default(),
    }
}

pub fn opencode_hook_config_status(config_dir: &Path) -> AIRuntimeToolHookConfigStatus {
    let expected = ["package.json", "plugins/dmux-runtime.js"];
    let missing = expected
        .iter()
        .filter(|relative| !config_dir.join(relative).exists())
        .map(|relative| relative.to_string())
        .collect::<Vec<_>>();
    AIRuntimeToolHookConfigStatus {
        configured: missing.is_empty(),
        config_path: config_dir.display().to_string(),
        missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_paths::app_slug;
    use std::fs;
    use uuid::Uuid;

    #[test]
    fn opencode_hook_config_status_matches_embedded_runtime_assets() {
        let home = std::env::temp_dir().join(format!("codux-opencode-hooks-{}", Uuid::new_v4()));
        let config = home.join("opencode-config");
        fs::create_dir_all(config.join("plugins")).unwrap();
        fs::write(config.join("package.json"), "{}").unwrap();
        fs::write(config.join("plugins/dmux-runtime.js"), "export {};").unwrap();

        let status = opencode_hook_config_status(&config);

        assert!(status.configured);
        assert!(status.missing.is_empty());
        fs::remove_dir_all(home).unwrap();
    }

}

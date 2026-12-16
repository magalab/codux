impl SettingsService {
    pub fn cycle_git_refresh(&self) -> Result<SettingsSummary, String> {
        let next = next_interval(&self.summary().git_refresh, &[30, 60, 120, 300, 600], 60);
        self.update_string("gitRefresh", next.to_string())
    }

    pub fn set_git_refresh(&self, seconds: &str) -> Result<SettingsSummary, String> {
        let seconds = numeric_string(seconds, 60, 1, 86_400).to_string();
        self.update_string("gitRefresh", seconds)
    }

    pub fn cycle_ai_refresh(&self) -> Result<SettingsSummary, String> {
        let next = next_interval(&self.summary().ai_refresh, &[60, 120, 180, 300, 600], 180);
        self.update_string("aiRefresh", next.to_string())
    }

    pub fn set_ai_refresh(&self, seconds: &str) -> Result<SettingsSummary, String> {
        let seconds = numeric_string(seconds, 180, 1, 86_400).to_string();
        self.update_string("aiRefresh", seconds)
    }

    pub fn cycle_ai_background_refresh(&self) -> Result<SettingsSummary, String> {
        let next = next_interval(
            &self.summary().ai_background_refresh,
            &[300, 600, 900, 1800],
            600,
        );
        self.update_string("aiBackgroundRefresh", next.to_string())
    }

    pub fn set_ai_background_refresh(&self, seconds: &str) -> Result<SettingsSummary, String> {
        let seconds = numeric_string(seconds, 600, 1, 86_400).to_string();
        self.update_string("aiBackgroundRefresh", seconds)
    }
}

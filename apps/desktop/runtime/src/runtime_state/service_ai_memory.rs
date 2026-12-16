impl RuntimeService {
    pub fn reload_project_ai_history(&self, project_path: &str) -> AIHistorySummary {
        load_ai_history(&self.support_dir, project_path)
    }

    pub fn reload_project_ai_session_detail(
        &self,
        project_path: &str,
        session_id: &str,
    ) -> AISessionDetail {
        let mut args = serde_json::Map::new();
        args.insert("sessionId".to_string(), session_id.into());
        if let Some(result) = self.hosted_ai_session(project_path, "detail", args) {
            return match result {
                Ok(value) => serde_json::from_value(value).unwrap_or_else(|error| AISessionDetail {
                    id: session_id.to_string(),
                    error: Some(error.to_string()),
                    ..Default::default()
                }),
                Err(error) => AISessionDetail {
                    id: session_id.to_string(),
                    error: Some(error),
                    ..Default::default()
                },
            };
        }
        AIHistoryService::new(self.support_dir.clone())
            .project_session_detail(project_path, session_id)
            .unwrap_or_else(|error| AISessionDetail {
                id: session_id.to_string(),
                error: Some(error),
                ..Default::default()
            })
    }

    pub fn fork_ai_session(
        &self,
        request: AISessionForkRequest,
    ) -> Result<AISessionForkResult, String> {
        let mut args = serde_json::Map::new();
        args.insert("projectId".to_string(), request.project_id.clone().into());
        args.insert("projectName".to_string(), request.project_name.clone().into());
        args.insert("sessionId".to_string(), request.session_id.clone().into());
        args.insert(
            "targetTool".to_string(),
            serde_json::to_value(request.target_tool).map_err(|error| error.to_string())?,
        );
        if let Some(result) = self.hosted_ai_session(&request.project_path, "fork", args) {
            return result.and_then(|value| {
                serde_json::from_value(value).map_err(|error| error.to_string())
            });
        }
        AIHistoryService::new(self.support_dir.clone()).fork_project_session(request)
    }

    pub fn rename_ai_session(
        &self,
        project_path: &str,
        session_id: &str,
        title: &str,
    ) -> Result<AIHistorySummary, String> {
        let mut args = serde_json::Map::new();
        args.insert("sessionId".to_string(), session_id.into());
        args.insert("title".to_string(), title.into());
        if let Some(result) = self.hosted_ai_session(project_path, "rename", args) {
            return result.and_then(|value| {
                serde_json::from_value(value).map_err(|error| error.to_string())
            });
        }
        AIHistoryService::new(self.support_dir.clone()).rename_project_session(
            project_path,
            session_id,
            title,
        )
    }

    pub fn remove_ai_session(
        &self,
        project_path: &str,
        session_id: &str,
    ) -> Result<AIHistorySummary, String> {
        let mut args = serde_json::Map::new();
        args.insert("sessionId".to_string(), session_id.into());
        if let Some(result) = self.hosted_ai_session(project_path, "remove", args) {
            return result.and_then(|value| {
                serde_json::from_value(value).map_err(|error| error.to_string())
            });
        }
        AIHistoryService::new(self.support_dir.clone())
            .remove_project_session(project_path, session_id)
    }

    pub fn reload_notifications(&self) -> NotificationSummary {
        load_notifications(&self.support_dir)
    }

    pub fn toggle_notification_channel(
        &self,
        channel_id: &str,
    ) -> Result<NotificationSummary, String> {
        NotificationService::new(self.support_dir.clone()).toggle_channel(channel_id)
    }

    pub fn set_notification_channel_enabled(
        &self,
        channel_id: &str,
        enabled: bool,
    ) -> Result<NotificationSummary, String> {
        NotificationService::new(self.support_dir.clone()).set_channel_enabled(channel_id, enabled)
    }

    pub fn update_notification_channel_string(
        &self,
        channel_id: &str,
        key: &str,
        value: &str,
    ) -> Result<NotificationSummary, String> {
        NotificationService::new(self.support_dir.clone())
            .update_channel_string(channel_id, key, value)
    }

    pub fn test_notification_channel(
        &self,
        channel_id: &str,
    ) -> Result<NotificationDispatchResult, String> {
        NotificationService::new(self.support_dir.clone()).test_channel(channel_id)
    }
}

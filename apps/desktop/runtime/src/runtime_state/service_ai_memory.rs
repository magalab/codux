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
}

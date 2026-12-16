use super::*;

pub(in crate::app) struct StatsWorkspaceView {
    app_entity: gpui::Entity<CoduxApp>,
    snapshot: super::workspace_stats::StatsWorkspaceSnapshot,
    scroll_handle: gpui::ScrollHandle,
    container_width: Option<Pixels>,
    project_table: gpui::Entity<
        gpui_component::table::TableState<super::workspace_stats::StatsProjectTableDelegate>,
    >,
}

impl StatsWorkspaceView {
    pub(super) fn new(
        app_entity: gpui::Entity<CoduxApp>,
        snapshot: super::workspace_stats::StatsWorkspaceSnapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let project_table = cx.new(|cx| {
            gpui_component::table::TableState::new(
                super::workspace_stats::StatsProjectTableDelegate::new(
                    snapshot.project_rows(),
                    snapshot.language().to_string(),
                ),
                window,
                cx,
            )
            .col_selectable(false)
            .col_movable(false)
        });
        Self {
            app_entity,
            snapshot,
            scroll_handle: gpui::ScrollHandle::default(),
            container_width: None,
            project_table,
        }
    }

    pub(in crate::app) fn set_snapshot(
        &mut self,
        snapshot: super::workspace_stats::StatsWorkspaceSnapshot,
        cx: &mut Context<Self>,
    ) {
        if self.snapshot == snapshot {
            return;
        }
        self.project_table.update(cx, |table, cx| {
            table
                .delegate_mut()
                .set_rows(snapshot.project_rows(), snapshot.language().to_string());
            table.refresh(cx);
            cx.notify();
        });
        self.snapshot = snapshot;
        cx.notify();
    }
}

impl Render for StatsWorkspaceView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        super::workspace_stats::stats_workspace_body(
            self.app_entity.clone(),
            self.project_table.clone(),
            self.scroll_handle.clone(),
            self.snapshot.clone(),
            self.container_width,
            cx,
        )
        .on_prepaint({
            let view = cx.entity();
            move |bounds, _, cx| {
                view.update(cx, |view, cx| {
                    let width = bounds.size.width;
                    if view
                        .container_width
                        .is_none_or(|recorded| (recorded - width).abs() > px(1.0))
                    {
                        view.container_width = Some(width);
                        cx.notify();
                    }
                });
            }
        })
        .into_any_element()
    }
}

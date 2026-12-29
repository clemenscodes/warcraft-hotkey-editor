use crate::services::custom_keys::context::use_custom_keys_service;
use crate::services::grid_layout::context::use_grid_layout;
use crate::services::navigation::app_view::{AppView, CollisionKind};
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, use_memo};
use hotkey_editor_application::collision::CollisionSummary;

pub(super) struct CollisionsButtonModel {
    pub(super) summary: CollisionSummary,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_collisions_button() -> CollisionsButtonModel {
    let custom_keys_service = use_custom_keys_service();
    let grid_layout = use_grid_layout();
    let summary_memo = use_memo(move || {
        let layout = *grid_layout.read();
        custom_keys_service.collision_summary(layout)
    });
    let navigation = use_view_navigation();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        let target = AppView::Collisions {
            kind: CollisionKind::Positions,
        };
        navigation.open_view(target);
    });
    let summary = summary_memo();
    CollisionsButtonModel {
        summary,
        click_handler,
    }
}

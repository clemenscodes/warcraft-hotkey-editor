use super::data::ACCESSIBLE_LABEL;
use crate::components::app::components::shell::components::icons::ICON_RESOLVE;
use crate::services::navigation::app_view::AppView;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};

pub(super) struct ResolveButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) accessible_label: &'static str,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_resolve_button() -> ResolveButtonPresentation {
    let navigation = use_view_navigation();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        navigation.open_view(AppView::Resolve)
    });
    ResolveButtonPresentation {
        icon: ICON_RESOLVE,
        accessible_label: ACCESSIBLE_LABEL,
        click_handler,
    }
}

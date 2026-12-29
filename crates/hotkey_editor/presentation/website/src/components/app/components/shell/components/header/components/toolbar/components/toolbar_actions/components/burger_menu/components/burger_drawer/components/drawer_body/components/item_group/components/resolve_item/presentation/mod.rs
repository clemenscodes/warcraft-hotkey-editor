use super::data::LABEL;
use super::model::ResolveItemModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_RESOLVE;
use crate::services::navigation::app_view::AppView;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub struct ResolveItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) role: Option<&'static str>,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_resolve_item(props: &ResolveItemModel) -> ResolveItemPresentation {
    let navigation = use_view_navigation();
    let close_handler = props.close_handler;
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        navigation.open_view(AppView::Resolve);
        close_handler.call(());
    });
    ResolveItemPresentation {
        icon: ICON_RESOLVE,
        label: String::from(LABEL),
        state: BurgerItemState::Idleness,
        role: Some("menuitem"),
        click_handler,
    }
}

impl Layer for ResolveItemPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for ResolveItemPresentation {
    type Model = ResolveItemModel;
}

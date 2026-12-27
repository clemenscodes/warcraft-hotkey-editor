use super::data::LABEL;
use super::model::BurgerResolveItemModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_RESOLVE;
use crate::services::customkeys::context::use_custom_keys_service;
use crate::services::navigation::app_view::AppView;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, use_memo};
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

pub struct BurgerResolveItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) lock_state: bool,
    pub(super) role: Option<&'static str>,
    pub(super) onclick: EventHandler<MouseEvent>,
}

pub(super) fn use_burger_resolve_item(
    props: &BurgerResolveItemModel,
) -> BurgerResolveItemPresentation {
    let navigation = use_view_navigation();
    let custom_keys_service = use_custom_keys_service();
    let keys = custom_keys_service.keys();
    let has_file_memo = use_memo(move || keys.read().is_some());
    let has_file = has_file_memo();
    let lock_state = !has_file;
    let on_close = props.on_close;
    let onclick = EventHandler::new(move |_event: MouseEvent| {
        navigation.apply(AppView::Resolve);
        on_close.call(());
    });
    BurgerResolveItemPresentation {
        icon: ICON_RESOLVE,
        label: String::from(LABEL),
        state: BurgerItemState::Idle,
        lock_state,
        role: Some("menuitem"),
        onclick,
    }
}

impl Layer for BurgerResolveItemPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for BurgerResolveItemPresentation {
    type Model = BurgerResolveItemModel;
}

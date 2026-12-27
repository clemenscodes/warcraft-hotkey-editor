use super::data::LABEL;
use super::model::RedoItemModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_REDO;
use crate::services::undo::context::use_undo_history;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

pub struct RedoItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) lock_state: bool,
    pub(super) role: Option<&'static str>,
    pub(super) onclick: EventHandler<MouseEvent>,
}

pub(super) fn use_redo_item(props: &RedoItemModel) -> RedoItemPresentation {
    let history = use_undo_history();
    let can_redo = history.can_redo();
    let lock_state = !can_redo;
    let on_close = props.on_close;
    let onclick = EventHandler::new(move |_event: MouseEvent| {
        history.redo();
        on_close.call(());
    });
    RedoItemPresentation {
        icon: ICON_REDO,
        label: String::from(LABEL),
        state: BurgerItemState::Idle,
        lock_state,
        role: Some("menuitem"),
        onclick,
    }
}

impl Layer for RedoItemPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for RedoItemPresentation {
    type Model = RedoItemModel;
}

use super::data::LABEL;
use super::model::UndoItemModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_UNDO;
use crate::services::undo::context::use_undo_history;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

pub struct UndoItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) lock_state: bool,
    pub(super) role: Option<&'static str>,
    pub(super) onclick: EventHandler<MouseEvent>,
}

pub(super) fn use_undo_item(props: &UndoItemModel) -> UndoItemPresentation {
    let history = use_undo_history();
    let can_undo = history.can_undo();
    let lock_state = !can_undo;
    let on_close = props.on_close;
    let onclick = EventHandler::new(move |_event: MouseEvent| {
        history.undo();
        on_close.call(());
    });
    UndoItemPresentation {
        icon: ICON_UNDO,
        label: String::from(LABEL),
        state: BurgerItemState::Idle,
        lock_state,
        role: Some("menuitem"),
        onclick,
    }
}

impl Layer for UndoItemPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UndoItemPresentation {
    type Model = UndoItemModel;
}

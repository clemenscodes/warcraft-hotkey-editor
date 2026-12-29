use super::view::MoveHotkeyToggleView;
use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MoveHotkeyToggleModel {
    pub check_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl From<&MoveHotkeyToggleView> for MoveHotkeyToggleModel {
    fn from(view: &MoveHotkeyToggleView) -> Self {
        let MoveHotkeyToggleView {
            check_state,
            toggle_handler,
        } = view.clone();
        Self {
            check_state,
            toggle_handler,
        }
    }
}

impl Layer for MoveHotkeyToggleModel {
    type Layer = PresentationLayer;
}

impl Model for MoveHotkeyToggleModel {
    type View = MoveHotkeyToggleView;
}

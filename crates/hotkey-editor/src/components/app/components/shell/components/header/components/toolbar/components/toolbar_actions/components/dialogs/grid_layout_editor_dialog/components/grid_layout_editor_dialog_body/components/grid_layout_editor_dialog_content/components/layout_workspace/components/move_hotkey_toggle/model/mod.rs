use super::view::MoveHotkeyToggleView;
use dioxus::prelude::{EventHandler, FormEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MoveHotkeyToggleModel {
    pub check_state: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&MoveHotkeyToggleView> for MoveHotkeyToggleModel {
    fn from(view: &MoveHotkeyToggleView) -> Self {
        let MoveHotkeyToggleView {
            check_state,
            on_toggle,
        } = view.clone();
        Self {
            check_state,
            on_toggle,
        }
    }
}

impl Layer for MoveHotkeyToggleModel {
    type Layer = PresentationLayer;
}

impl Model for MoveHotkeyToggleModel {
    type View = MoveHotkeyToggleView;
}

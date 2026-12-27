use super::view::MoveHotkeyCheckboxView;
use dioxus::prelude::{EventHandler, FormEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MoveHotkeyCheckboxModel {
    pub check_state: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&MoveHotkeyCheckboxView> for MoveHotkeyCheckboxModel {
    fn from(view: &MoveHotkeyCheckboxView) -> Self {
        let MoveHotkeyCheckboxView {
            check_state,
            on_toggle,
        } = view.clone();
        Self {
            check_state,
            on_toggle,
        }
    }
}

impl Layer for MoveHotkeyCheckboxModel {
    type Layer = PresentationLayer;
}

impl Model for MoveHotkeyCheckboxModel {
    type View = MoveHotkeyCheckboxView;
}

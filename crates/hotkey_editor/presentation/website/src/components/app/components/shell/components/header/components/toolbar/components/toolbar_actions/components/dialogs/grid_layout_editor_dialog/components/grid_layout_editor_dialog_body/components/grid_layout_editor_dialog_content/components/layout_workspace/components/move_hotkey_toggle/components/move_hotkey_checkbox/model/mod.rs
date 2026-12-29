use super::view::MoveHotkeyCheckboxView;
use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MoveHotkeyCheckboxModel {
    pub check_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl From<&MoveHotkeyCheckboxView> for MoveHotkeyCheckboxModel {
    fn from(view: &MoveHotkeyCheckboxView) -> Self {
        let MoveHotkeyCheckboxView {
            check_state,
            toggle_handler,
        } = view.clone();
        Self {
            check_state,
            toggle_handler,
        }
    }
}

impl Layer for MoveHotkeyCheckboxModel {
    type Layer = PresentationLayer;
}

impl Model for MoveHotkeyCheckboxModel {
    type View = MoveHotkeyCheckboxView;
}

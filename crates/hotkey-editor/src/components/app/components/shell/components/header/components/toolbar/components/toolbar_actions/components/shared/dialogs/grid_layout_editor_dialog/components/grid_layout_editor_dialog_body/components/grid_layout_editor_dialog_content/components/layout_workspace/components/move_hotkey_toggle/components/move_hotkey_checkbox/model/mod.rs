use super::view::MoveHotkeyCheckboxView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MoveHotkeyCheckboxModel {
    pub checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&MoveHotkeyCheckboxView> for MoveHotkeyCheckboxModel {
    fn from(view: &MoveHotkeyCheckboxView) -> Self {
        let MoveHotkeyCheckboxView { checked, on_toggle } = view.clone();
        Self { checked, on_toggle }
    }
}

impl Layer for MoveHotkeyCheckboxModel {
    type Layer = PresentationLayer;
}

impl Model for MoveHotkeyCheckboxModel {
    type View = MoveHotkeyCheckboxView;
}

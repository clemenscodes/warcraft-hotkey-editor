use super::view::MoveHotkeyToggleView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MoveHotkeyToggleModel {
    pub checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl From<&MoveHotkeyToggleView> for MoveHotkeyToggleModel {
    fn from(view: &MoveHotkeyToggleView) -> Self {
        let MoveHotkeyToggleView { checked, on_toggle } = view.clone();
        Self { checked, on_toggle }
    }
}

impl Layer for MoveHotkeyToggleModel {
    type Layer = PresentationLayer;
}

impl Model for MoveHotkeyToggleModel {
    type View = MoveHotkeyToggleView;
}

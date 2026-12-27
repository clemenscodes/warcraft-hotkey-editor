use super::view::HotkeyAltPositionPickerExplainerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyAltPositionPickerExplainerModel {
    #[props(into)]
    pub text: String,
}

impl From<&HotkeyAltPositionPickerExplainerView> for HotkeyAltPositionPickerExplainerModel {
    fn from(view: &HotkeyAltPositionPickerExplainerView) -> Self {
        let HotkeyAltPositionPickerExplainerView { text } = view.clone();
        Self { text }
    }
}

impl Layer for HotkeyAltPositionPickerExplainerModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyAltPositionPickerExplainerModel {
    type View = HotkeyAltPositionPickerExplainerView;
}

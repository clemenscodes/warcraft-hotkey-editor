use super::view::SystemHotkeysSectionIntroView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysSectionIntroModel {
    #[props(into)]
    pub text: String,
}

impl From<&SystemHotkeysSectionIntroView> for SystemHotkeysSectionIntroModel {
    fn from(view: &SystemHotkeysSectionIntroView) -> Self {
        let SystemHotkeysSectionIntroView { text } = view.clone();
        Self { text }
    }
}

impl Layer for SystemHotkeysSectionIntroModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysSectionIntroModel {
    type View = SystemHotkeysSectionIntroView;
}

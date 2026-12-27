use super::view::SystemHotkeysBreadcrumbsTriggerLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&SystemHotkeysBreadcrumbsTriggerLabelView> for SystemHotkeysBreadcrumbsTriggerLabelModel {
    fn from(view: &SystemHotkeysBreadcrumbsTriggerLabelView) -> Self {
        let SystemHotkeysBreadcrumbsTriggerLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for SystemHotkeysBreadcrumbsTriggerLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysBreadcrumbsTriggerLabelModel {
    type View = SystemHotkeysBreadcrumbsTriggerLabelView;
}

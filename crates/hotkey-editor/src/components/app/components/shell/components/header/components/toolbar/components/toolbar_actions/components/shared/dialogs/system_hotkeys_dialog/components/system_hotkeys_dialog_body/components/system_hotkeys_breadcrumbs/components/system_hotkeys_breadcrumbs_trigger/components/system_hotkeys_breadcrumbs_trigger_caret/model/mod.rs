use super::view::SystemHotkeysBreadcrumbsTriggerCaretView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerCaretModel {
    pub is_open: bool,
}

impl From<&SystemHotkeysBreadcrumbsTriggerCaretView> for SystemHotkeysBreadcrumbsTriggerCaretModel {
    fn from(view: &SystemHotkeysBreadcrumbsTriggerCaretView) -> Self {
        let SystemHotkeysBreadcrumbsTriggerCaretView { is_open } = view.clone();
        Self { is_open }
    }
}

impl Layer for SystemHotkeysBreadcrumbsTriggerCaretModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysBreadcrumbsTriggerCaretModel {
    type View = SystemHotkeysBreadcrumbsTriggerCaretView;
}

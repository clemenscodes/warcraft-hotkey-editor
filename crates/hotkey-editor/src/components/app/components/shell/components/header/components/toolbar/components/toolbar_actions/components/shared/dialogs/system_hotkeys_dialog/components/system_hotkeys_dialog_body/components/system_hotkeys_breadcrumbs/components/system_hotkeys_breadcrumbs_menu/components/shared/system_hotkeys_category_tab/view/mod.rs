use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::SystemHotkeysCategory;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysCategoryTabView {
    pub category: SystemHotkeysCategory,
    pub is_active: bool,
    pub has_separator: bool,
    pub menu_open: bool,
    pub picker_open: Signal<bool>,
}

impl Layer for SystemHotkeysCategoryTabView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysCategoryTabView {}

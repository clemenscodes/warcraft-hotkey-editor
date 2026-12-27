use dioxus::prelude::Signal;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Clone, PartialEq)]
pub struct CategoryMenuView {
    pub active_category: Signal<SystemHotkeyCategory>,
    pub picker_open: Signal<bool>,
    pub is_open: bool,
}

impl Layer for CategoryMenuView {
    type Layer = PresentationLayer;
}

impl View for CategoryMenuView {}

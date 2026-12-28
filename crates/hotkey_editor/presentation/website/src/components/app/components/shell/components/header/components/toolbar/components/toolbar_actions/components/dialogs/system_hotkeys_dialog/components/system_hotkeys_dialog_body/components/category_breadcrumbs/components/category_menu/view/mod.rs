use dioxus::prelude::{Props, Signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryMenuView {
    pub active_category: Signal<SystemHotkeyCategory>,
    pub picker_state: Signal<bool>,
    pub open_state: bool,
}

impl Layer for CategoryMenuView {
    type Layer = PresentationLayer;
}

impl View for CategoryMenuView {}

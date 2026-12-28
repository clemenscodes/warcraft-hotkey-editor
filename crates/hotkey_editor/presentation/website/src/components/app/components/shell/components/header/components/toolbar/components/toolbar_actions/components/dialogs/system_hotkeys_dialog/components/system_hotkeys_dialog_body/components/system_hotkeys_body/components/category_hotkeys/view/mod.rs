use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryHotkeysView {
    pub category: SystemHotkeyCategory,
}

impl Layer for CategoryHotkeysView {
    type Layer = PresentationLayer;
}

impl View for CategoryHotkeysView {}

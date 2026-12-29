use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryHotkeysView {
    pub category: SystemHotkeyCategory,
}

impl Layer for CategoryHotkeysView {
    type Layer = PresentationLayer;
}

impl View for CategoryHotkeysView {}

use dioxus::prelude::{Props, Signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysCategoryTabView {
    pub category: SystemHotkeyCategory,
    pub activity: bool,
    pub separator_presence: bool,
    #[props(default = false)]
    pub menu_state: bool,
    pub picker_state: Signal<bool>,
}

impl Layer for SystemHotkeysCategoryTabView {
    type Layer = PresentationLayer;
}

impl View for SystemHotkeysCategoryTabView {}

use dioxus::prelude::{Props, Signal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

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

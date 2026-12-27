use super::view::SystemHotkeysCategoryTabView;
use dioxus::prelude::{Props, Signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysCategoryTabModel {
    pub category: SystemHotkeyCategory,
    pub is_active: bool,
    pub has_separator: bool,
    #[props(default = false)]
    pub menu_open: bool,
    pub picker_open: Signal<bool>,
}

impl From<&SystemHotkeysCategoryTabView> for SystemHotkeysCategoryTabModel {
    fn from(view: &SystemHotkeysCategoryTabView) -> Self {
        let SystemHotkeysCategoryTabView {
            category,
            is_active,
            has_separator,
            menu_open,
            picker_open,
        } = view.clone();
        Self {
            category,
            is_active,
            has_separator,
            menu_open,
            picker_open,
        }
    }
}

impl Layer for SystemHotkeysCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysCategoryTabModel {
    type View = SystemHotkeysCategoryTabView;
}

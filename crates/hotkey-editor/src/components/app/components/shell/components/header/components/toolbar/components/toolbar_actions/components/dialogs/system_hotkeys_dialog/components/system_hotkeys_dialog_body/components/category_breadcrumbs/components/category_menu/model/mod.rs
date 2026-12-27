use super::view::CategoryMenuView;
use dioxus::prelude::{Props, Signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryMenuModel {
    pub active_category: Signal<SystemHotkeyCategory>,
    pub picker_open: Signal<bool>,
    pub is_open: bool,
}

impl From<&CategoryMenuView> for CategoryMenuModel {
    fn from(view: &CategoryMenuView) -> Self {
        let CategoryMenuView {
            active_category,
            picker_open,
            is_open,
        } = view.clone();
        Self {
            active_category,
            picker_open,
            is_open,
        }
    }
}

impl Layer for CategoryMenuModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryMenuModel {
    type View = CategoryMenuView;
}

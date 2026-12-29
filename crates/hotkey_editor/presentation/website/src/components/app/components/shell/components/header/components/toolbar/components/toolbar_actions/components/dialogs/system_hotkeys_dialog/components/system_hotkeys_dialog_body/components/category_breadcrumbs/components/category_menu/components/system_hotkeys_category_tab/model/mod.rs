use super::view::SystemHotkeysCategoryTabView;
use dioxus::prelude::Signal;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysCategoryTabModel {
    pub category: SystemHotkeyCategory,
    pub activity: bool,
    pub separator_presence: bool,
    pub menu_state: bool,
    pub picker_state: Signal<bool>,
}

impl From<&SystemHotkeysCategoryTabView> for SystemHotkeysCategoryTabModel {
    fn from(view: &SystemHotkeysCategoryTabView) -> Self {
        let SystemHotkeysCategoryTabView {
            category,
            activity,
            separator_presence,
            menu_state,
            picker_state,
        } = view.clone();
        Self {
            category,
            activity,
            separator_presence,
            menu_state,
            picker_state,
        }
    }
}

impl Layer for SystemHotkeysCategoryTabModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysCategoryTabModel {
    type View = SystemHotkeysCategoryTabView;
}

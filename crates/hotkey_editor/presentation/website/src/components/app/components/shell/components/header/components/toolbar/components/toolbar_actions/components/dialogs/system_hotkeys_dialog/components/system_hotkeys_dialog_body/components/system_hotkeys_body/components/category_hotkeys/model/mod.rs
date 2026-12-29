use super::view::CategoryHotkeysView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

#[derive(Clone, PartialEq)]
pub struct CategoryHotkeysModel {
    pub category: SystemHotkeyCategory,
}

impl From<&CategoryHotkeysView> for CategoryHotkeysModel {
    fn from(view: &CategoryHotkeysView) -> Self {
        let category = view.category;
        Self { category }
    }
}

impl Layer for CategoryHotkeysModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryHotkeysModel {
    type View = CategoryHotkeysView;
}

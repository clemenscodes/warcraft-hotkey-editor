use super::view::CategoryHotkeysView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_api::SystemHotkeysCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryHotkeysModel {
    pub category: SystemHotkeysCategory,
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

use super::view::CategoryBreadcrumbsView;
use dioxus::prelude::{Props, Signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryBreadcrumbsModel {
    pub active_category: Signal<SystemHotkeyCategory>,
}

impl From<&CategoryBreadcrumbsView> for CategoryBreadcrumbsModel {
    fn from(view: &CategoryBreadcrumbsView) -> Self {
        let CategoryBreadcrumbsView { active_category } = view.clone();
        Self { active_category }
    }
}

impl Layer for CategoryBreadcrumbsModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryBreadcrumbsModel {
    type View = CategoryBreadcrumbsView;
}

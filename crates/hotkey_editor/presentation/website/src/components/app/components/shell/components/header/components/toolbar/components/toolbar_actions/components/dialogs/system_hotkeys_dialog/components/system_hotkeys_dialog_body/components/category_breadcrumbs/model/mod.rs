use super::view::CategoryBreadcrumbsView;
use dioxus::prelude::Signal;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

#[derive(Clone, PartialEq)]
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

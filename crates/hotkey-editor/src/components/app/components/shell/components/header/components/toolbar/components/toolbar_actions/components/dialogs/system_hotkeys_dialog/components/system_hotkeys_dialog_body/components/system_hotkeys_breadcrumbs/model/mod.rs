use super::view::SystemHotkeysBreadcrumbsView;
use dioxus::prelude::{Props, Signal};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_api::SystemHotkeysCategory;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsModel {
    pub active_category: Signal<SystemHotkeysCategory>,
}

impl From<&SystemHotkeysBreadcrumbsView> for SystemHotkeysBreadcrumbsModel {
    fn from(view: &SystemHotkeysBreadcrumbsView) -> Self {
        let SystemHotkeysBreadcrumbsView { active_category } = view.clone();
        Self { active_category }
    }
}

impl Layer for SystemHotkeysBreadcrumbsModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysBreadcrumbsModel {
    type View = SystemHotkeysBreadcrumbsView;
}

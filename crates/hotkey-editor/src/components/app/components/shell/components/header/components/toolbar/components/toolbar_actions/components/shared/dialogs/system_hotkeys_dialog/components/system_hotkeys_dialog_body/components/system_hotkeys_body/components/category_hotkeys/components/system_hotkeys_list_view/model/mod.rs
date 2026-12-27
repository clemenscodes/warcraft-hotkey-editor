use super::view::SystemHotkeysListViewView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::SystemHotkeysCategory;

#[derive(Props, Clone, PartialEq)]
pub struct SystemHotkeysListViewModel {
    pub category: SystemHotkeysCategory,
}

impl From<&SystemHotkeysListViewView> for SystemHotkeysListViewModel {
    fn from(view: &SystemHotkeysListViewView) -> Self {
        let SystemHotkeysListViewView { category } = view.clone();
        Self { category }
    }
}

impl Layer for SystemHotkeysListViewModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysListViewModel {
    type View = SystemHotkeysListViewView;
}

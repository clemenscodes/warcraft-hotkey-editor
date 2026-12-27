use super::view::CategoryChevronView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryChevronModel {
    pub is_collapsed: bool,
}

impl From<&CategoryChevronView> for CategoryChevronModel {
    fn from(view: &CategoryChevronView) -> Self {
        let CategoryChevronView { is_collapsed } = view.clone();
        Self { is_collapsed }
    }
}

impl Layer for CategoryChevronModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryChevronModel {
    type View = CategoryChevronView;
}

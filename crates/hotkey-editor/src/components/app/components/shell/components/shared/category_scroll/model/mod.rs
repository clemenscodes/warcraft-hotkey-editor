use super::view::CategoryScrollView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::UnitCatalogGroup;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryScrollModel {
    pub groups: Vec<UnitCatalogGroup>,
}

impl From<&CategoryScrollView> for CategoryScrollModel {
    fn from(view: &CategoryScrollView) -> Self {
        let CategoryScrollView { groups } = view.clone();
        Self { groups }
    }
}

impl Layer for CategoryScrollModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryScrollModel {
    type View = CategoryScrollView;
}

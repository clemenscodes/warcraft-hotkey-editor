use super::view::UnitCategorySectionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::UnitCatalogGroup;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCategorySectionModel {
    pub group: UnitCatalogGroup,
}

impl From<&UnitCategorySectionView> for UnitCategorySectionModel {
    fn from(view: &UnitCategorySectionView) -> Self {
        let UnitCategorySectionView { group } = view.clone();
        Self { group }
    }
}

impl Layer for UnitCategorySectionModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCategorySectionModel {
    type View = UnitCategorySectionView;
}

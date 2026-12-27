use super::view::UnitCategorySectionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_application::unit::listing::UnitGroup;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCategorySectionModel {
    pub group: UnitGroup,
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

use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::UnitCatalogGroup;

#[derive(Clone, PartialEq)]
pub struct UnitCategorySectionView {
    pub group: UnitCatalogGroup,
}

impl Layer for UnitCategorySectionView {
    type Layer = PresentationLayer;
}

impl View for UnitCategorySectionView {}

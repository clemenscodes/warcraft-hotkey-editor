use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_application::unit::listing::UnitGroup;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCategorySectionView {
    pub group: UnitGroup,
}

impl Layer for UnitCategorySectionView {
    type Layer = PresentationLayer;
}

impl View for UnitCategorySectionView {}

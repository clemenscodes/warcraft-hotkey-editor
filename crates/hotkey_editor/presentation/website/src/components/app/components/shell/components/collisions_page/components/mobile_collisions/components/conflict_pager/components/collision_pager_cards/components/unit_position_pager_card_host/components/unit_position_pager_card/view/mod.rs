use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionPagerCardView {
    pub unit: UnitPositionUnitView,
}

impl Layer for UnitPositionPagerCardView {
    type Layer = PresentationLayer;
}

impl View for UnitPositionPagerCardView {}

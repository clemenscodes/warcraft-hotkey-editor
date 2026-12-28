use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionPagerCardHostView {
    pub unit: UnitPositionUnitView,
}

impl Layer for UnitPositionPagerCardHostView {
    type Layer = PresentationLayer;
}

impl View for UnitPositionPagerCardHostView {}

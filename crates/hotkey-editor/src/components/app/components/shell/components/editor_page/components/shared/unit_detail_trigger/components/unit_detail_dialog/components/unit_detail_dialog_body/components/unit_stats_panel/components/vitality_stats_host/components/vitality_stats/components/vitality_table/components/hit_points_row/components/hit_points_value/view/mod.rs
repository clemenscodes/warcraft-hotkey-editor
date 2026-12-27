use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::HitPoints;

#[derive(Clone, PartialEq)]
pub struct HitPointsValueView {
    pub value: HitPoints,
}

impl Layer for HitPointsValueView {
    type Layer = PresentationLayer;
}

impl View for HitPointsValueView {}

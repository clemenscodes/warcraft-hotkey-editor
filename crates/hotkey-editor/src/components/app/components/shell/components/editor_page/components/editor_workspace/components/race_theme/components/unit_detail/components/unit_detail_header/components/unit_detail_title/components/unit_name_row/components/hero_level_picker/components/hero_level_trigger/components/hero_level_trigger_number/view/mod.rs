use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct HeroLevelTriggerNumberView {
    pub number: String,
}

impl Layer for HeroLevelTriggerNumberView {
    type Layer = PresentationLayer;
}

impl View for HeroLevelTriggerNumberView {}

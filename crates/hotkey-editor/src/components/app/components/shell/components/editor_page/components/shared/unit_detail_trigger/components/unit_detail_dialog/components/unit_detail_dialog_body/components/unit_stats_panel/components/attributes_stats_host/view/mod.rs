use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::HeroStatistics;

#[derive(Clone, PartialEq)]
pub struct AttributesStatsHostView {
    pub hero: Option<HeroStatistics>,
}

impl Layer for AttributesStatsHostView {
    type Layer = PresentationLayer;
}

impl View for AttributesStatsHostView {}

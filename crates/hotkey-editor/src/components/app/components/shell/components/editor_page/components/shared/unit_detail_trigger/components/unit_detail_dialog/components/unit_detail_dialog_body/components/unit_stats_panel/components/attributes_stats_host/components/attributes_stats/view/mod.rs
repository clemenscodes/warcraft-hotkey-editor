use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_api::HeroStatistics;

#[derive(Clone, PartialEq)]
pub struct AttributesStatsView {
    pub hero: Option<HeroStatistics>,
}

impl Layer for AttributesStatsView {
    type Layer = PresentationLayer;
}

impl View for AttributesStatsView {}

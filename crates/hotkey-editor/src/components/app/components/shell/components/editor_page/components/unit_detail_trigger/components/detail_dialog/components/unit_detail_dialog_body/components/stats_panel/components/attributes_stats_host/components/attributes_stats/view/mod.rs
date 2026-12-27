use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::HeroStatistics;

#[derive(Clone, PartialEq)]
pub struct AttributesStatsView {
    pub hero: Option<HeroStatistics>,
}

impl Layer for AttributesStatsView {
    type Layer = PresentationLayer;
}

impl View for AttributesStatsView {}

use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_statistics::HeroStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct AttributesStatisticsHostView {
    pub hero: Option<HeroStatistics>,
}

impl Layer for AttributesStatisticsHostView {
    type Layer = PresentationLayer;
}

impl View for AttributesStatisticsHostView {}

use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::statistics::hero::HeroStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct AttributesStatisticsHostView {
    pub hero: Option<HeroStatistics>,
}

impl Layer for AttributesStatisticsHostView {
    type Layer = PresentationLayer;
}

impl View for AttributesStatisticsHostView {}

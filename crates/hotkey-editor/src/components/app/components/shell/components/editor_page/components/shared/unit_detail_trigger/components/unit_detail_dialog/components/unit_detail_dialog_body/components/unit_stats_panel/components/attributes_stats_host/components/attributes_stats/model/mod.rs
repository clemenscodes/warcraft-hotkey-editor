use super::view::AttributesStatsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::HeroStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct AttributesStatsModel {
    pub hero: Option<HeroStatistics>,
}

impl From<&AttributesStatsView> for AttributesStatsModel {
    fn from(view: &AttributesStatsView) -> Self {
        let AttributesStatsView { hero } = view.clone();
        Self { hero }
    }
}

impl Layer for AttributesStatsModel {
    type Layer = PresentationLayer;
}

impl Model for AttributesStatsModel {
    type View = AttributesStatsView;
}

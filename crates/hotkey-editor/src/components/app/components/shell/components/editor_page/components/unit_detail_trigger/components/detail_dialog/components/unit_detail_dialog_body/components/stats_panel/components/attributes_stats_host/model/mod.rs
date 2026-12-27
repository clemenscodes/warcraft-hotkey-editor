use super::view::AttributesStatsHostView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HeroStatistics;

#[derive(Props, Clone, PartialEq)]
pub struct AttributesStatsHostModel {
    pub hero: Option<HeroStatistics>,
}

impl From<&AttributesStatsHostView> for AttributesStatsHostModel {
    fn from(view: &AttributesStatsHostView) -> Self {
        let AttributesStatsHostView { hero } = view.clone();
        Self { hero }
    }
}

impl Layer for AttributesStatsHostModel {
    type Layer = PresentationLayer;
}

impl Model for AttributesStatsHostModel {
    type View = AttributesStatsHostView;
}

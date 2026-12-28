use super::view::AttributesStatisticsView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HeroStatistics;

#[derive(Clone, PartialEq)]
pub struct AttributesStatisticsModel {
    pub hero: Option<HeroStatistics>,
}

impl From<&AttributesStatisticsView> for AttributesStatisticsModel {
    fn from(view: &AttributesStatisticsView) -> Self {
        let AttributesStatisticsView { hero } = view.clone();
        Self { hero }
    }
}

impl Layer for AttributesStatisticsModel {
    type Layer = PresentationLayer;
}

impl Model for AttributesStatisticsModel {
    type View = AttributesStatisticsView;
}

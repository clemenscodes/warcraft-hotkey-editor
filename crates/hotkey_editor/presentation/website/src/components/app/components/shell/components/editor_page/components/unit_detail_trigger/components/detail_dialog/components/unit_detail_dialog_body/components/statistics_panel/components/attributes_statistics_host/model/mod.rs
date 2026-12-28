use super::view::AttributesStatisticsHostView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HeroStatistics;

#[derive(Clone, PartialEq)]
pub struct AttributesStatisticsHostModel {
    pub hero: Option<HeroStatistics>,
}

impl From<&AttributesStatisticsHostView> for AttributesStatisticsHostModel {
    fn from(view: &AttributesStatisticsHostView) -> Self {
        let AttributesStatisticsHostView { hero } = view.clone();
        Self { hero }
    }
}

impl Layer for AttributesStatisticsHostModel {
    type Layer = PresentationLayer;
}

impl Model for AttributesStatisticsHostModel {
    type View = AttributesStatisticsHostView;
}

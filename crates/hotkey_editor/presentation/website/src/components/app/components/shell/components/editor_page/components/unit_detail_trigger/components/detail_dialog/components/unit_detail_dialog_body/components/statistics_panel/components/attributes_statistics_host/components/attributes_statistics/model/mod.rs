use super::view::AttributesStatisticsView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::hero::HeroStatistics;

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

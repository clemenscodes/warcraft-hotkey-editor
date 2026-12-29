use super::view::AttributesStatisticsHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::hero::HeroStatistics;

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

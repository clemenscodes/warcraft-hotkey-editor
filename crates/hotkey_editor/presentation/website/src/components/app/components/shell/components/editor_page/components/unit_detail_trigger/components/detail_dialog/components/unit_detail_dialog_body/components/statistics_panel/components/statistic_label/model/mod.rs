use super::view::StatisticLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct StatisticLabelModel {
    pub text: String,
}

impl From<&StatisticLabelView> for StatisticLabelModel {
    fn from(view: &StatisticLabelView) -> Self {
        let StatisticLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for StatisticLabelModel {
    type Layer = PresentationLayer;
}

impl Model for StatisticLabelModel {
    type View = StatisticLabelView;
}

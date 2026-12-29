use super::view::ActiveStatisticGainView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveStatisticGainModel {
    pub text: String,
}

impl From<&ActiveStatisticGainView> for ActiveStatisticGainModel {
    fn from(view: &ActiveStatisticGainView) -> Self {
        let ActiveStatisticGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveStatisticGainModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveStatisticGainModel {
    type View = ActiveStatisticGainView;
}

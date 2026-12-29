use super::view::ActiveStatisticValueView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveStatisticValueModel {
    pub text: String,
}

impl From<&ActiveStatisticValueView> for ActiveStatisticValueModel {
    fn from(view: &ActiveStatisticValueView) -> Self {
        let ActiveStatisticValueView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveStatisticValueModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveStatisticValueModel {
    type View = ActiveStatisticValueView;
}

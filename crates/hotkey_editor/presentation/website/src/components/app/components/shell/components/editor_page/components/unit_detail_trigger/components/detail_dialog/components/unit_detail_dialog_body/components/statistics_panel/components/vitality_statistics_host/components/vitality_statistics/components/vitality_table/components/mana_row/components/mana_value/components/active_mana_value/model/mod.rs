use super::view::ActiveManaValueView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveManaValueModel {
    pub text: String,
}

impl From<&ActiveManaValueView> for ActiveManaValueModel {
    fn from(view: &ActiveManaValueView) -> Self {
        let ActiveManaValueView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveManaValueModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveManaValueModel {
    type View = ActiveManaValueView;
}

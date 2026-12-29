use super::view::ActiveManaRegenerationGainView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveManaRegenerationGainModel {
    pub text: String,
}

impl From<&ActiveManaRegenerationGainView> for ActiveManaRegenerationGainModel {
    fn from(view: &ActiveManaRegenerationGainView) -> Self {
        let ActiveManaRegenerationGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ActiveManaRegenerationGainModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveManaRegenerationGainModel {
    type View = ActiveManaRegenerationGainView;
}

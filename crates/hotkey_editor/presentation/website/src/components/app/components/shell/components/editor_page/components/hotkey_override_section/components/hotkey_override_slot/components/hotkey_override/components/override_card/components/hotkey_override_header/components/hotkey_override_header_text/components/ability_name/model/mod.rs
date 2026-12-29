use super::view::AbilityNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AbilityNameModel {
    pub text: String,
}

impl From<&AbilityNameView> for AbilityNameModel {
    fn from(view: &AbilityNameView) -> Self {
        let AbilityNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AbilityNameModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityNameModel {
    type View = AbilityNameView;
}

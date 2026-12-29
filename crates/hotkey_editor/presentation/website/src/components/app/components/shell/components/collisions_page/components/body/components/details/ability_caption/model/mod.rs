use super::view::AbilityCaptionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct AbilityCaptionModel {
    pub text: String,
}

impl From<&AbilityCaptionView> for AbilityCaptionModel {
    fn from(view: &AbilityCaptionView) -> Self {
        let AbilityCaptionView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AbilityCaptionModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityCaptionModel {
    type View = AbilityCaptionView;
}

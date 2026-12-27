use super::view::AbilityCaptionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct AbilityCaptionModel {
    #[props(into)]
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

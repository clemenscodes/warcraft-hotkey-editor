use super::view::CardCaptionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct CardCaptionModel {
    pub text: String,
}

impl From<&CardCaptionView> for CardCaptionModel {
    fn from(view: &CardCaptionView) -> Self {
        let CardCaptionView { text } = view.clone();
        Self { text }
    }
}

impl Layer for CardCaptionModel {
    type Layer = PresentationLayer;
}

impl Model for CardCaptionModel {
    type View = CardCaptionView;
}

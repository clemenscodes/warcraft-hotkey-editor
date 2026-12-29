use super::view::RivalKeyView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct RivalKeyModel {
    pub text: String,
}

impl From<&RivalKeyView> for RivalKeyModel {
    fn from(view: &RivalKeyView) -> Self {
        let RivalKeyView { text } = view.clone();
        Self { text }
    }
}

impl Layer for RivalKeyModel {
    type Layer = PresentationLayer;
}

impl Model for RivalKeyModel {
    type View = RivalKeyView;
}

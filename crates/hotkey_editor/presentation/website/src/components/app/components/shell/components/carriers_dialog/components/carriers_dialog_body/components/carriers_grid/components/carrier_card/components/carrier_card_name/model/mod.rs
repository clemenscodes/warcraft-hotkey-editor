use super::view::CarrierCardNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct CarrierCardNameModel {
    pub text: String,
}

impl From<&CarrierCardNameView> for CarrierCardNameModel {
    fn from(view: &CarrierCardNameView) -> Self {
        let CarrierCardNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for CarrierCardNameModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierCardNameModel {
    type View = CarrierCardNameView;
}

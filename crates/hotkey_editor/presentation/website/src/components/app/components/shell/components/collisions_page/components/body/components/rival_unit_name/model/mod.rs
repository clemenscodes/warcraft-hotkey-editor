use super::view::RivalUnitNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct RivalUnitNameModel {
    pub text: String,
}

impl From<&RivalUnitNameView> for RivalUnitNameModel {
    fn from(view: &RivalUnitNameView) -> Self {
        let RivalUnitNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for RivalUnitNameModel {
    type Layer = PresentationLayer;
}

impl Model for RivalUnitNameModel {
    type View = RivalUnitNameView;
}

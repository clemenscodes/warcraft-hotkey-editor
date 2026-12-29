use super::view::UnitNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitNameModel {
    pub text: String,
}

impl From<&UnitNameView> for UnitNameModel {
    fn from(view: &UnitNameView) -> Self {
        let UnitNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UnitNameModel {
    type Layer = PresentationLayer;
}

impl Model for UnitNameModel {
    type View = UnitNameView;
}

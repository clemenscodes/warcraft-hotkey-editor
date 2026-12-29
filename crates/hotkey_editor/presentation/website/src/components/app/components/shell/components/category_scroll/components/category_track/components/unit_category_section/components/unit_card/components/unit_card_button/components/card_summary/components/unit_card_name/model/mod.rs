use super::view::UnitCardNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitCardNameModel {
    pub text: String,
}

impl From<&UnitCardNameView> for UnitCardNameModel {
    fn from(view: &UnitCardNameView) -> Self {
        let UnitCardNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UnitCardNameModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCardNameModel {
    type View = UnitCardNameView;
}

use super::view::ObjectIdentityView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct ObjectIdentityModel {
    pub text: String,
}

impl From<&ObjectIdentityView> for ObjectIdentityModel {
    fn from(view: &ObjectIdentityView) -> Self {
        let ObjectIdentityView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ObjectIdentityModel {
    type Layer = PresentationLayer;
}

impl Model for ObjectIdentityModel {
    type View = ObjectIdentityView;
}

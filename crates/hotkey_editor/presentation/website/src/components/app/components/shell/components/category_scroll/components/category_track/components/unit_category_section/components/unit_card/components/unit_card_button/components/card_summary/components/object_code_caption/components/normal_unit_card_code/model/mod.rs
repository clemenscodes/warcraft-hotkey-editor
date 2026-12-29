use super::view::NormalUnitCardIdentityView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct NormalUnitCardIdentityModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&NormalUnitCardIdentityView> for NormalUnitCardIdentityModel {
    fn from(view: &NormalUnitCardIdentityView) -> Self {
        let NormalUnitCardIdentityView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for NormalUnitCardIdentityModel {
    type Layer = PresentationLayer;
}

impl Model for NormalUnitCardIdentityModel {
    type View = NormalUnitCardIdentityView;
}

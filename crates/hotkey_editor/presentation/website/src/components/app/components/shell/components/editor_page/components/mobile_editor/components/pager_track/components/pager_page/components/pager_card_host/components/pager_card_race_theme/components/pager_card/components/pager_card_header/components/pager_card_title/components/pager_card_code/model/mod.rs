use super::view::PagerCardIdentityView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerCardIdentityModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&PagerCardIdentityView> for PagerCardIdentityModel {
    fn from(view: &PagerCardIdentityView) -> Self {
        let PagerCardIdentityView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for PagerCardIdentityModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardIdentityModel {
    type View = PagerCardIdentityView;
}

use super::view::SlotObjectIdentityView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct SlotObjectIdentityModel {
    pub object_identity: ObjectIdentity,
}

impl From<&SlotObjectIdentityView> for SlotObjectIdentityModel {
    fn from(view: &SlotObjectIdentityView) -> Self {
        let SlotObjectIdentityView { object_identity } = view.clone();
        Self { object_identity }
    }
}

impl Layer for SlotObjectIdentityModel {
    type Layer = PresentationLayer;
}

impl Model for SlotObjectIdentityModel {
    type View = SlotObjectIdentityView;
}

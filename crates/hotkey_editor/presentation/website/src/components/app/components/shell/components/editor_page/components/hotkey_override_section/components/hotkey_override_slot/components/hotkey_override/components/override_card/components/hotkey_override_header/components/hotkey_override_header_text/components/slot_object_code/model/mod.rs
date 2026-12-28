use super::view::SlotObjectIdentityView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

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

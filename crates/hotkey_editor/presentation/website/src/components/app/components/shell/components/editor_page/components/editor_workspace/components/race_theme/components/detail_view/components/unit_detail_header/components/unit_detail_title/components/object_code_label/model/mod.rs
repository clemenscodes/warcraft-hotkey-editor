use super::view::ObjectIdentityLabelView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct ObjectIdentityLabelModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&ObjectIdentityLabelView> for ObjectIdentityLabelModel {
    fn from(view: &ObjectIdentityLabelView) -> Self {
        let ObjectIdentityLabelView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for ObjectIdentityLabelModel {
    type Layer = PresentationLayer;
}

impl Model for ObjectIdentityLabelModel {
    type View = ObjectIdentityLabelView;
}

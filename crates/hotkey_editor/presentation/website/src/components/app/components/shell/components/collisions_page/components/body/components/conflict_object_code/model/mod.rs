use super::view::ConflictObjectIdentityView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct ConflictObjectIdentityModel {
    pub object_identity: ObjectIdentity,
}

impl From<&ConflictObjectIdentityView> for ConflictObjectIdentityModel {
    fn from(view: &ConflictObjectIdentityView) -> Self {
        let ConflictObjectIdentityView { object_identity } = view.clone();
        Self { object_identity }
    }
}

impl Layer for ConflictObjectIdentityModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictObjectIdentityModel {
    type View = ConflictObjectIdentityView;
}

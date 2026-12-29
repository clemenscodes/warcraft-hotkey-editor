use super::view::ConflictObjectIdentityView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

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

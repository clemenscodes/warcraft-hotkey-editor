use super::state::UnitCardIdentityState;
use super::view::ObjectIdentityCaptionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct ObjectIdentityCaptionModel {
    pub unit_identity: ObjectIdentity,
    pub selection_state: bool,
}

impl ObjectIdentityCaptionModel {
    pub(super) fn state(&self) -> UnitCardIdentityState {
        if self.selection_state {
            UnitCardIdentityState::Selection
        } else {
            UnitCardIdentityState::Standard
        }
    }
}

impl From<&ObjectIdentityCaptionView> for ObjectIdentityCaptionModel {
    fn from(view: &ObjectIdentityCaptionView) -> Self {
        let ObjectIdentityCaptionView {
            unit_identity,
            selection_state,
        } = view.clone();
        Self {
            unit_identity,
            selection_state,
        }
    }
}

impl Layer for ObjectIdentityCaptionModel {
    type Layer = PresentationLayer;
}

impl Model for ObjectIdentityCaptionModel {
    type View = ObjectIdentityCaptionView;
}

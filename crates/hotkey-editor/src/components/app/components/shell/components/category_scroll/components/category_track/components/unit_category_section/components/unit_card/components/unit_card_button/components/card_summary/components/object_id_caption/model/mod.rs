use super::state::UnitCardIdState;
use super::view::ObjectIdCaptionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct ObjectIdCaptionModel {
    pub unit_id: ObjectIdentity,
    pub selection_state: bool,
}

impl ObjectIdCaptionModel {
    pub(super) fn state(&self) -> UnitCardIdState {
        if self.selection_state {
            UnitCardIdState::Selected
        } else {
            UnitCardIdState::Normal
        }
    }
}

impl From<&ObjectIdCaptionView> for ObjectIdCaptionModel {
    fn from(view: &ObjectIdCaptionView) -> Self {
        let ObjectIdCaptionView {
            unit_id,
            selection_state,
        } = view.clone();
        Self {
            unit_id,
            selection_state,
        }
    }
}

impl Layer for ObjectIdCaptionModel {
    type Layer = PresentationLayer;
}

impl Model for ObjectIdCaptionModel {
    type View = ObjectIdCaptionView;
}

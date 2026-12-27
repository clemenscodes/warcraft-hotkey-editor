use super::state::UnitCardIdState;
use super::view::UnitCardIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardIdModel {
    pub unit_id: WarcraftObjectId,
    pub selection_state: bool,
}

impl UnitCardIdModel {
    pub(super) fn state(&self) -> UnitCardIdState {
        if self.selection_state {
            UnitCardIdState::Selected
        } else {
            UnitCardIdState::Normal
        }
    }
}

impl From<&UnitCardIdView> for UnitCardIdModel {
    fn from(view: &UnitCardIdView) -> Self {
        let UnitCardIdView {
            unit_id,
            selection_state,
        } = view.clone();
        Self {
            unit_id,
            selection_state,
        }
    }
}

impl Layer for UnitCardIdModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCardIdModel {
    type View = UnitCardIdView;
}

use super::state::UnitCardIdState;
use super::view::UnitCardIdView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct UnitCardIdModel {
    pub unit_id: WarcraftObjectId,
    pub is_selected: bool,
}

impl UnitCardIdModel {
    pub(super) fn state(&self) -> UnitCardIdState {
        if self.is_selected {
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
            is_selected,
        } = view.clone();
        Self {
            unit_id,
            is_selected,
        }
    }
}

impl Layer for UnitCardIdModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCardIdModel {
    type View = UnitCardIdView;
}

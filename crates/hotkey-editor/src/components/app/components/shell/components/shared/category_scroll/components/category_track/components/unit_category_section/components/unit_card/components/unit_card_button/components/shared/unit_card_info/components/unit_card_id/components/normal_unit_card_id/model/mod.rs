use super::view::NormalUnitCardIdView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct NormalUnitCardIdModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&NormalUnitCardIdView> for NormalUnitCardIdModel {
    fn from(view: &NormalUnitCardIdView) -> Self {
        let NormalUnitCardIdView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for NormalUnitCardIdModel {
    type Layer = PresentationLayer;
}

impl Model for NormalUnitCardIdModel {
    type View = NormalUnitCardIdView;
}

use super::view::UnitIdView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct UnitIdModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&UnitIdView> for UnitIdModel {
    fn from(view: &UnitIdView) -> Self {
        let UnitIdView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for UnitIdModel {
    type Layer = PresentationLayer;
}

impl Model for UnitIdModel {
    type View = UnitIdView;
}

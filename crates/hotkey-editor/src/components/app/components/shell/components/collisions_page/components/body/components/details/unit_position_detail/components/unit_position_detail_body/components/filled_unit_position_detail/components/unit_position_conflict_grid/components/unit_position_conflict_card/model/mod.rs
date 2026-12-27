use super::view::UnitPositionConflictCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionConflictView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionConflictCardModel {
    pub conflict: UnitPositionConflictView,
    pub unit_id: WarcraftObjectId,
}

impl From<&UnitPositionConflictCardView> for UnitPositionConflictCardModel {
    fn from(view: &UnitPositionConflictCardView) -> Self {
        let UnitPositionConflictCardView { conflict, unit_id } = view.clone();
        Self { conflict, unit_id }
    }
}

impl Layer for UnitPositionConflictCardModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionConflictCardModel {
    type View = UnitPositionConflictCardView;
}

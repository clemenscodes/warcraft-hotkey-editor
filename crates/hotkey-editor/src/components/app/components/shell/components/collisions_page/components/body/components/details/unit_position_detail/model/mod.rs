use super::view::UnitPositionDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionDetailModel {
    pub units: Vec<UnitPositionUnitView>,
}

impl From<&UnitPositionDetailView> for UnitPositionDetailModel {
    fn from(view: &UnitPositionDetailView) -> Self {
        let UnitPositionDetailView { units } = view.clone();
        Self { units }
    }
}

impl Layer for UnitPositionDetailModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionDetailModel {
    type View = UnitPositionDetailView;
}

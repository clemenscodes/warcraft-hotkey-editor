use super::view::UnitPositionsContentView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionsContentModel {
    pub units: Vec<UnitPositionUnitView>,
}

impl From<&UnitPositionsContentView> for UnitPositionsContentModel {
    fn from(view: &UnitPositionsContentView) -> Self {
        let UnitPositionsContentView { units } = view.clone();
        Self { units }
    }
}

impl Layer for UnitPositionsContentModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionsContentModel {
    type View = UnitPositionsContentView;
}

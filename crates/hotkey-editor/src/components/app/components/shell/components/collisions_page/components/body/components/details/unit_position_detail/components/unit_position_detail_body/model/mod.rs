use super::view::UnitPositionDetailBodyView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionDetailBodyModel {
    pub units: Vec<UnitPositionUnitView>,
}

impl From<&UnitPositionDetailBodyView> for UnitPositionDetailBodyModel {
    fn from(view: &UnitPositionDetailBodyView) -> Self {
        let UnitPositionDetailBodyView { units } = view.clone();
        Self { units }
    }
}

impl Layer for UnitPositionDetailBodyModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionDetailBodyModel {
    type View = UnitPositionDetailBodyView;
}

impl ddd::Layered for UnitPositionDetailBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for UnitPositionDetailBodyModel {
    type View = UnitPositionDetailBodyView;
}

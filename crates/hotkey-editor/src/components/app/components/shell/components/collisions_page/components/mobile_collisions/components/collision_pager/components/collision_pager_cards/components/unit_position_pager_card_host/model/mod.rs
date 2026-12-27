use super::view::UnitPositionPagerCardHostView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionPagerCardHostModel {
    pub unit: UnitPositionUnitView,
}

impl From<&UnitPositionPagerCardHostView> for UnitPositionPagerCardHostModel {
    fn from(view: &UnitPositionPagerCardHostView) -> Self {
        let UnitPositionPagerCardHostView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for UnitPositionPagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionPagerCardHostModel {
    type View = UnitPositionPagerCardHostView;
}

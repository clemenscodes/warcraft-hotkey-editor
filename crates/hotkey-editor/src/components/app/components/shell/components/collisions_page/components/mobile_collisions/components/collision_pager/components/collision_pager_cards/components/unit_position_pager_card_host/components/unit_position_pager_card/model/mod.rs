use super::view::UnitPositionPagerCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPositionPagerCardModel {
    pub unit: UnitPositionUnitView,
}

impl From<&UnitPositionPagerCardView> for UnitPositionPagerCardModel {
    fn from(view: &UnitPositionPagerCardView) -> Self {
        let UnitPositionPagerCardView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for UnitPositionPagerCardModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionPagerCardModel {
    type View = UnitPositionPagerCardView;
}

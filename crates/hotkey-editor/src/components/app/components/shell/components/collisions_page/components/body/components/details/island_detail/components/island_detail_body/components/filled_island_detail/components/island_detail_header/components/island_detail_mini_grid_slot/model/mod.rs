use super::view::IslandDetailMiniGridSlotView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct IslandDetailMiniGridSlotModel {
    pub coordinate: GridCoordinate,
}

impl From<&IslandDetailMiniGridSlotView> for IslandDetailMiniGridSlotModel {
    fn from(view: &IslandDetailMiniGridSlotView) -> Self {
        let IslandDetailMiniGridSlotView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for IslandDetailMiniGridSlotModel {
    type Layer = PresentationLayer;
}

impl Model for IslandDetailMiniGridSlotModel {
    type View = IslandDetailMiniGridSlotView;
}

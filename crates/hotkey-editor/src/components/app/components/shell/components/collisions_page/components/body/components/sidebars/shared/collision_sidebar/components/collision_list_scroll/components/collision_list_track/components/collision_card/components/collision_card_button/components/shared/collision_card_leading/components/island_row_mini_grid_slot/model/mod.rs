use super::view::IslandRowMiniGridSlotView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct IslandRowMiniGridSlotModel {
    pub coordinate: GridCoordinate,
}

impl From<&IslandRowMiniGridSlotView> for IslandRowMiniGridSlotModel {
    fn from(view: &IslandRowMiniGridSlotView) -> Self {
        let IslandRowMiniGridSlotView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for IslandRowMiniGridSlotModel {
    type Layer = PresentationLayer;
}

impl Model for IslandRowMiniGridSlotModel {
    type View = IslandRowMiniGridSlotView;
}

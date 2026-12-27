use super::view::MiniGridSlotView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct MiniGridSlotModel {
    pub coordinate: Coordinate,
}

impl From<&MiniGridSlotView> for MiniGridSlotModel {
    fn from(view: &MiniGridSlotView) -> Self {
        let MiniGridSlotView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for MiniGridSlotModel {
    type Layer = PresentationLayer;
}

impl Model for MiniGridSlotModel {
    type View = MiniGridSlotView;
}

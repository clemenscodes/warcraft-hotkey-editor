use super::view::ConflictPositionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictPositionModel {
    pub coordinate: GridCoordinate,
    #[props(default)]
    pub is_top: bool,
}

impl From<&ConflictPositionView> for ConflictPositionModel {
    fn from(view: &ConflictPositionView) -> Self {
        let ConflictPositionView { coordinate, is_top } = view.clone();
        Self { coordinate, is_top }
    }
}

impl Layer for ConflictPositionModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictPositionModel {
    type View = ConflictPositionView;
}

use super::view::InlineConflictPositionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct InlineConflictPositionModel {
    pub coordinate: GridCoordinate,
}

impl From<&InlineConflictPositionView> for InlineConflictPositionModel {
    fn from(view: &InlineConflictPositionView) -> Self {
        let InlineConflictPositionView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for InlineConflictPositionModel {
    type Layer = PresentationLayer;
}

impl Model for InlineConflictPositionModel {
    type View = InlineConflictPositionView;
}

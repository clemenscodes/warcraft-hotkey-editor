use super::view::TopConflictPositionView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct TopConflictPositionModel {
    pub coordinate: GridCoordinate,
}

impl From<&TopConflictPositionView> for TopConflictPositionModel {
    fn from(view: &TopConflictPositionView) -> Self {
        let TopConflictPositionView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for TopConflictPositionModel {
    type Layer = PresentationLayer;
}

impl Model for TopConflictPositionModel {
    type View = TopConflictPositionView;
}

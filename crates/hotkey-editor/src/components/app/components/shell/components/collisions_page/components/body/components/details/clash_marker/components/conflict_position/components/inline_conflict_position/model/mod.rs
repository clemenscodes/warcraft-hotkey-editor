use super::view::InlineConflictPositionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct InlineConflictPositionModel {
    pub coordinate: Coordinate,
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

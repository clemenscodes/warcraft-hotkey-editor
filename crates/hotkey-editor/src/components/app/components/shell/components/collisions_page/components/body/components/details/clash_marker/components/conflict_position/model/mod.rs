use super::view::ConflictPositionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictPositionModel {
    pub coordinate: Coordinate,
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

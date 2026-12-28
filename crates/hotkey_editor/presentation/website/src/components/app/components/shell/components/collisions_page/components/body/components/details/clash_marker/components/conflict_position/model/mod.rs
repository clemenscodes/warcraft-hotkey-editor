use super::view::ConflictPositionView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Clone, PartialEq)]
pub struct ConflictPositionModel {
    pub coordinate: Coordinate,
    pub top_row_state: bool,
}

impl From<&ConflictPositionView> for ConflictPositionModel {
    fn from(view: &ConflictPositionView) -> Self {
        let ConflictPositionView {
            coordinate,
            top_row_state,
        } = view.clone();
        Self {
            coordinate,
            top_row_state,
        }
    }
}

impl Layer for ConflictPositionModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictPositionModel {
    type View = ConflictPositionView;
}

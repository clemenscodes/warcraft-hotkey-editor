use super::view::ConflictPositionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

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

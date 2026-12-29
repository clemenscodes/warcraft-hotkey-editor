use super::view::TopConflictPositionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct TopConflictPositionModel {
    pub coordinate: Coordinate,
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

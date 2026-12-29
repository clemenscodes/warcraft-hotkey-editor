use super::view::InlineConflictPositionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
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

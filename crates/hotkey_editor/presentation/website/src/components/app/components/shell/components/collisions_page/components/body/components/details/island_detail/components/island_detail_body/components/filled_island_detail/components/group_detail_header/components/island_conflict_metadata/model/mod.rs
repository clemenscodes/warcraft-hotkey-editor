use super::view::IslandConflictMetadataView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct IslandConflictMetadataModel {
    pub coordinate: Coordinate,
    pub count: usize,
}

impl From<&IslandConflictMetadataView> for IslandConflictMetadataModel {
    fn from(view: &IslandConflictMetadataView) -> Self {
        let IslandConflictMetadataView { coordinate, count } = view.clone();
        Self { coordinate, count }
    }
}

impl Layer for IslandConflictMetadataModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictMetadataModel {
    type View = IslandConflictMetadataView;
}

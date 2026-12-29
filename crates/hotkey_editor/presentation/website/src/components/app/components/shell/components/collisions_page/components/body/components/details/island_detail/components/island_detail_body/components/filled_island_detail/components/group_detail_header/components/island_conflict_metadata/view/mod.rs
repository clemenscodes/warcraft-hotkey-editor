use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictMetadataView {
    pub coordinate: Coordinate,
    pub count: usize,
}

impl Layer for IslandConflictMetadataView {
    type Layer = PresentationLayer;
}

impl View for IslandConflictMetadataView {}

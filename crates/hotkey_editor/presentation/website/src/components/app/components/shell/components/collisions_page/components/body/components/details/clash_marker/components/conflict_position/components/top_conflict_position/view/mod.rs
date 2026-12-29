use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct TopConflictPositionView {
    pub coordinate: Coordinate,
}

impl Layer for TopConflictPositionView {
    type Layer = PresentationLayer;
}

impl View for TopConflictPositionView {}

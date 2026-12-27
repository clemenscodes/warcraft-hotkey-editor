use super::state::ConflictMarker;
use super::view::ConflictMarkerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictMarkerModel {
    pub marker: ConflictMarker,
    #[props(default)]
    pub is_top: bool,
}

impl From<&ConflictMarkerView> for ConflictMarkerModel {
    fn from(view: &ConflictMarkerView) -> Self {
        let ConflictMarkerView { marker, is_top } = view.clone();
        Self { marker, is_top }
    }
}

impl Layer for ConflictMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictMarkerModel {
    type View = ConflictMarkerView;
}

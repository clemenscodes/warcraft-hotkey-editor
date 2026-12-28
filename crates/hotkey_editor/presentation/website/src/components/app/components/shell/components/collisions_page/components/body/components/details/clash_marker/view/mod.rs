use super::state::ClashMarker;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ClashMarkerView {
    pub marker: ClashMarker,
    #[props(default)]
    pub top_row_state: bool,
}

impl Layer for ClashMarkerView {
    type Layer = PresentationLayer;
}

impl View for ClashMarkerView {}

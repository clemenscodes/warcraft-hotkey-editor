use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SegmentChoice {
    pub key: &'static str,
    pub label: &'static str,
    pub is_active: bool,
    pub on_pick: EventHandler<MouseEvent>,
}

#[derive(Clone, PartialEq)]
pub struct SegmentedControlView {
    pub options: Vec<SegmentChoice>,
}

impl Layer for SegmentedControlView {
    type Layer = PresentationLayer;
}

impl View for SegmentedControlView {}

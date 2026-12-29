use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Clone, PartialEq)]
pub struct SegmentChoice {
    pub key: &'static str,
    pub label: &'static str,
    pub activity: bool,
    pub pick_handler: EventHandler<MouseEvent>,
}

#[derive(Props, Clone, PartialEq)]
pub struct SegmentedControlView {
    pub options: Vec<SegmentChoice>,
}

impl Layer for SegmentedControlView {
    type Layer = PresentationLayer;
}

impl View for SegmentedControlView {}

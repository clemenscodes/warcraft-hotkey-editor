use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct InteractiveSurfaceView {
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub aria_haspopup: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub lock_state: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for InteractiveSurfaceView {
    type Layer = PresentationLayer;
}

impl View for InteractiveSurfaceView {}

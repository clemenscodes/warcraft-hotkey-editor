use super::state::SurfaceState;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ToolbarButtonSurfaceView {
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub state: SurfaceState,
    pub lock_state: bool,
    pub aria_haspopup: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for ToolbarButtonSurfaceView {
    type Layer = PresentationLayer;
}

impl View for ToolbarButtonSurfaceView {}

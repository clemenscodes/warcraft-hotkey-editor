use super::state::SurfaceState;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct ToolbarButtonSurfaceView {
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub state: SurfaceState,
    pub disabled: bool,
    pub aria_haspopup: Option<&'static str>,
    pub aria_expanded: Option<bool>,
    pub aria_pressed: Option<bool>,
    pub onclick: EventHandler<MouseEvent>,
}

impl Layer for ToolbarButtonSurfaceView {
    type Layer = PresentationLayer;
}

impl View for ToolbarButtonSurfaceView {}

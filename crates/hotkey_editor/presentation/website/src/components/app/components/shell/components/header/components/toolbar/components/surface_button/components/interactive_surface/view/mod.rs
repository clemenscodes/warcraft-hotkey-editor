use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct InteractiveSurfaceView {
    pub icon: &'static str,
    pub accessible_label: &'static str,
    pub popup_kind: Option<&'static str>,
    pub expansion_state: Option<bool>,
    pub press_state: Option<bool>,
    pub lock_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for InteractiveSurfaceView {
    type Layer = PresentationLayer;
}

impl View for InteractiveSurfaceView {}

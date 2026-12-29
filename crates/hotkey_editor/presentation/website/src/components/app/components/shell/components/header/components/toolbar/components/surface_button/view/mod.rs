use super::state::SurfaceState;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct SurfaceButtonView {
    pub icon: &'static str,
    pub accessible_label: &'static str,
    #[props(default)]
    pub state: SurfaceState,
    #[props(default)]
    pub lock_state: bool,
    #[props(default)]
    pub popup_kind: Option<&'static str>,
    #[props(default)]
    pub expansion_state: Option<bool>,
    #[props(default)]
    pub press_state: Option<bool>,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for SurfaceButtonView {
    type Layer = PresentationLayer;
}

impl View for SurfaceButtonView {}

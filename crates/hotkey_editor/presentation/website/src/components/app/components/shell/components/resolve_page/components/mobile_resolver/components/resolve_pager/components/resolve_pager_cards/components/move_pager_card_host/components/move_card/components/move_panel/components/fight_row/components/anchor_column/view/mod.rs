use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AnchorColumnView {
    pub move_view: MoveView,
}

impl Layer for AnchorColumnView {
    type Layer = PresentationLayer;
}

impl View for AnchorColumnView {}

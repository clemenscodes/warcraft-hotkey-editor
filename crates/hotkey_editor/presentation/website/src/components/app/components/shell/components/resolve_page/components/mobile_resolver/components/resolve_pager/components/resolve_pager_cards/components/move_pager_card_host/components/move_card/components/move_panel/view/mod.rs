use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MovePanelView {
    pub move_view: MoveView,
}

impl Layer for MovePanelView {
    type Layer = PresentationLayer;
}

impl View for MovePanelView {}

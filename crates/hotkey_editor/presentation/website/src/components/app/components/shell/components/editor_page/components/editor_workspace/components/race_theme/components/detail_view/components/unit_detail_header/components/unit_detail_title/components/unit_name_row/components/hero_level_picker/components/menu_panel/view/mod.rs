use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MenuPanelView {
    pub close_handler: EventHandler<()>,
}

impl Layer for MenuPanelView {
    type Layer = PresentationLayer;
}

impl View for MenuPanelView {}

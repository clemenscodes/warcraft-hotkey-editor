use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct LevelBackdropView {
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for LevelBackdropView {
    type Layer = PresentationLayer;
}

impl View for LevelBackdropView {}

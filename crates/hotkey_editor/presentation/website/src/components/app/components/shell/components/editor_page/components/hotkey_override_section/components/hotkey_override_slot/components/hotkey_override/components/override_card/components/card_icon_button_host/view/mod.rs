use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CardIconButtonHostView {
    #[props(into)]
    pub title: String,
    pub icon: &'static str,
    pub accessible_label: &'static str,
    pub click_handler: EventHandler<()>,
}

impl Layer for CardIconButtonHostView {
    type Layer = PresentationLayer;
}

impl View for CardIconButtonHostView {}

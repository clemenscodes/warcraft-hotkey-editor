use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct AdoptionBarView {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
    pub adoption_state: bool,
    pub adoption_handler: EventHandler<MouseEvent>,
}

impl Layer for AdoptionBarView {
    type Layer = PresentationLayer;
}

impl View for AdoptionBarView {}

use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CountLineView {
    #[props(into)]
    pub moves_text: String,
    pub unresolved_count: usize,
}

impl Layer for CountLineView {
    type Layer = PresentationLayer;
}

impl View for CountLineView {}

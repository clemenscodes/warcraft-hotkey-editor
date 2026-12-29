use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct UnbindableNoteView {
    #[props(into)]
    pub text: String,
}

impl Layer for UnbindableNoteView {
    type Layer = PresentationLayer;
}

impl View for UnbindableNoteView {}

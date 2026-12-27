use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct UnbindableNoteView {
    pub text: String,
}

impl Layer for UnbindableNoteView {
    type Layer = PresentationLayer;
}

impl View for UnbindableNoteView {}

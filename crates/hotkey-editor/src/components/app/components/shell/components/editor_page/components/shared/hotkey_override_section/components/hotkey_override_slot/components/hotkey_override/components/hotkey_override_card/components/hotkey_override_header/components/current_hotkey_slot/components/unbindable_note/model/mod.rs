use super::view::UnbindableNoteView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnbindableNoteModel {
    #[props(into)]
    pub text: String,
}

impl From<&UnbindableNoteView> for UnbindableNoteModel {
    fn from(view: &UnbindableNoteView) -> Self {
        let UnbindableNoteView { text } = view.clone();
        Self { text }
    }
}

impl Layer for UnbindableNoteModel {
    type Layer = PresentationLayer;
}

impl Model for UnbindableNoteModel {
    type View = UnbindableNoteView;
}

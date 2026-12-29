use super::view::UnbindableNoteView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnbindableNoteModel {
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

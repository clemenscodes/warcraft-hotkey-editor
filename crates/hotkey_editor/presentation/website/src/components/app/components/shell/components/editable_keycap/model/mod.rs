use super::state::EditableKeycapState;
use super::view::EditableKeycapView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct EditableKeycapModel {
    pub label: String,
    pub state: EditableKeycapState,
}

impl From<&EditableKeycapView> for EditableKeycapModel {
    fn from(view: &EditableKeycapView) -> Self {
        let EditableKeycapView { label, state } = view.clone();
        Self { label, state }
    }
}

impl Layer for EditableKeycapModel {
    type Layer = PresentationLayer;
}

impl Model for EditableKeycapModel {
    type View = EditableKeycapView;
}

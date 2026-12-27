use super::state::EditableKeycapState;
use super::view::EditableKeycapView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EditableKeycapModel {
    #[props(into)]
    pub label: String,
    #[props(default)]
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

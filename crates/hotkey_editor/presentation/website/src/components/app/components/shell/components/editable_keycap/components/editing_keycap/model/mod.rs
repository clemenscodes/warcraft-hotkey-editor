use super::view::EditingKeycapView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct EditingKeycapModel {
    pub label: String,
}

impl From<&EditingKeycapView> for EditingKeycapModel {
    fn from(view: &EditingKeycapView) -> Self {
        let EditingKeycapView { label } = view.clone();
        Self { label }
    }
}

impl Layer for EditingKeycapModel {
    type Layer = PresentationLayer;
}

impl Model for EditingKeycapModel {
    type View = EditingKeycapView;
}

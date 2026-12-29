use super::view::SelectionRingView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SelectionRingModel {
    pub selection: bool,
}

impl From<&SelectionRingView> for SelectionRingModel {
    fn from(view: &SelectionRingView) -> Self {
        let SelectionRingView { selection } = view.clone();
        Self { selection }
    }
}

impl Layer for SelectionRingModel {
    type Layer = PresentationLayer;
}

impl Model for SelectionRingModel {
    type View = SelectionRingView;
}

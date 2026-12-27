use super::view::SelectionRingView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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

use super::view::SelectionRingView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SelectionRingModel {
    pub selected: bool,
}

impl From<&SelectionRingView> for SelectionRingModel {
    fn from(view: &SelectionRingView) -> Self {
        let SelectionRingView { selected } = view.clone();
        Self { selected }
    }
}

impl Layer for SelectionRingModel {
    type Layer = PresentationLayer;
}

impl Model for SelectionRingModel {
    type View = SelectionRingView;
}

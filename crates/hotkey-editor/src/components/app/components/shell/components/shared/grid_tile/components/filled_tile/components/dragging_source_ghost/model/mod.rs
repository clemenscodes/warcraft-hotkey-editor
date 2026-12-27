use super::view::DraggingSourceGhostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DraggingSourceGhostModel {
    pub active: bool,
}

impl From<&DraggingSourceGhostView> for DraggingSourceGhostModel {
    fn from(view: &DraggingSourceGhostView) -> Self {
        let DraggingSourceGhostView { active } = view.clone();
        Self { active }
    }
}

impl Layer for DraggingSourceGhostModel {
    type Layer = PresentationLayer;
}

impl Model for DraggingSourceGhostModel {
    type View = DraggingSourceGhostView;
}

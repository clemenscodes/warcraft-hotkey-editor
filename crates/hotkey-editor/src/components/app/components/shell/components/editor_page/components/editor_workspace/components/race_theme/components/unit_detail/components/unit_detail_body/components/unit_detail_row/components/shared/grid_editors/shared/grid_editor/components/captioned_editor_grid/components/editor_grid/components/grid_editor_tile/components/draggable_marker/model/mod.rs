use super::view::DraggableMarkerView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DraggableMarkerModel {
    pub active: bool,
}

impl From<&DraggableMarkerView> for DraggableMarkerModel {
    fn from(view: &DraggableMarkerView) -> Self {
        let DraggableMarkerView { active } = view.clone();
        Self { active }
    }
}

impl Layer for DraggableMarkerModel {
    type Layer = PresentationLayer;
}

impl Model for DraggableMarkerModel {
    type View = DraggableMarkerView;
}

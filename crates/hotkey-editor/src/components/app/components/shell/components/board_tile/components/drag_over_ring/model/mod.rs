use super::view::DragOverRingView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DragOverRingModel {
    pub active: bool,
}

impl From<&DragOverRingView> for DragOverRingModel {
    fn from(view: &DragOverRingView) -> Self {
        let DragOverRingView { active } = view.clone();
        Self { active }
    }
}

impl Layer for DragOverRingModel {
    type Layer = PresentationLayer;
}

impl Model for DragOverRingModel {
    type View = DragOverRingView;
}

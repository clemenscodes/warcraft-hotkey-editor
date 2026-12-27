use super::view::IdleKeycapView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IdleKeycapModel {
    #[props(into)]
    pub label: String,
}

impl From<&IdleKeycapView> for IdleKeycapModel {
    fn from(view: &IdleKeycapView) -> Self {
        let IdleKeycapView { label } = view.clone();
        Self { label }
    }
}

impl Layer for IdleKeycapModel {
    type Layer = PresentationLayer;
}

impl Model for IdleKeycapModel {
    type View = IdleKeycapView;
}

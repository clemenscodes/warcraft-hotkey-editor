use super::view::ClearLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ClearLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&ClearLabelView> for ClearLabelModel {
    fn from(view: &ClearLabelView) -> Self {
        let ClearLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ClearLabelModel {
    type Layer = PresentationLayer;
}

impl Model for ClearLabelModel {
    type View = ClearLabelView;
}

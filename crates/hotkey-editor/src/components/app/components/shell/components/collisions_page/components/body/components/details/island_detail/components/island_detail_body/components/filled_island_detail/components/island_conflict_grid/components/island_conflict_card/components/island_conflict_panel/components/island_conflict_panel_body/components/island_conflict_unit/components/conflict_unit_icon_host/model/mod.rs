use super::view::ConflictUnitIconHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictUnitIconHostModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&ConflictUnitIconHostView> for ConflictUnitIconHostModel {
    fn from(view: &ConflictUnitIconHostView) -> Self {
        let ConflictUnitIconHostView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for ConflictUnitIconHostModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictUnitIconHostModel {
    type View = ConflictUnitIconHostView;
}

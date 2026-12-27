use super::view::ConflictUnitIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictUnitIconModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&ConflictUnitIconView> for ConflictUnitIconModel {
    fn from(view: &ConflictUnitIconView) -> Self {
        let ConflictUnitIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for ConflictUnitIconModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictUnitIconModel {
    type View = ConflictUnitIconView;
}

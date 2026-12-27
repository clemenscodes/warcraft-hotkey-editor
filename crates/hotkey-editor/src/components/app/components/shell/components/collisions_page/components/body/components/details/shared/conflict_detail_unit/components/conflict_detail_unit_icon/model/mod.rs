use super::view::ConflictDetailUnitIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictDetailUnitIconModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&ConflictDetailUnitIconView> for ConflictDetailUnitIconModel {
    fn from(view: &ConflictDetailUnitIconView) -> Self {
        let ConflictDetailUnitIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for ConflictDetailUnitIconModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictDetailUnitIconModel {
    type View = ConflictDetailUnitIconView;
}

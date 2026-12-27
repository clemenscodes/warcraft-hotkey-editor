use super::view::ResolveSectionTabCountView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolveSectionTabCountModel {
    pub count: usize,
}

impl From<&ResolveSectionTabCountView> for ResolveSectionTabCountModel {
    fn from(view: &ResolveSectionTabCountView) -> Self {
        let ResolveSectionTabCountView { count } = view.clone();
        Self { count }
    }
}

impl Layer for ResolveSectionTabCountModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveSectionTabCountModel {
    type View = ResolveSectionTabCountView;
}

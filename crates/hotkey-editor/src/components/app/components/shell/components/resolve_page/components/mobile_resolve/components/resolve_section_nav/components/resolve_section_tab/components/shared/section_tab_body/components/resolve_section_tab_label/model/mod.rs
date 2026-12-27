use super::view::ResolveSectionTabLabelView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ResolveSectionTabLabelModel {
    #[props(into)]
    pub text: String,
}

impl From<&ResolveSectionTabLabelView> for ResolveSectionTabLabelModel {
    fn from(view: &ResolveSectionTabLabelView) -> Self {
        let ResolveSectionTabLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ResolveSectionTabLabelModel {
    type Layer = PresentationLayer;
}

impl Model for ResolveSectionTabLabelModel {
    type View = ResolveSectionTabLabelView;
}

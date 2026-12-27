use super::view::ReasonBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct ReasonBadgeModel {
    #[props(into)]
    pub label: String,
}

impl From<&ReasonBadgeView> for ReasonBadgeModel {
    fn from(view: &ReasonBadgeView) -> Self {
        let ReasonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for ReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for ReasonBadgeModel {
    type View = ReasonBadgeView;
}

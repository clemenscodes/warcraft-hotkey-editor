use super::view::SpillReasonBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SpillReasonBadgeModel {
    #[props(into)]
    pub label: String,
}

impl From<&SpillReasonBadgeView> for SpillReasonBadgeModel {
    fn from(view: &SpillReasonBadgeView) -> Self {
        let SpillReasonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for SpillReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for SpillReasonBadgeModel {
    type View = SpillReasonBadgeView;
}

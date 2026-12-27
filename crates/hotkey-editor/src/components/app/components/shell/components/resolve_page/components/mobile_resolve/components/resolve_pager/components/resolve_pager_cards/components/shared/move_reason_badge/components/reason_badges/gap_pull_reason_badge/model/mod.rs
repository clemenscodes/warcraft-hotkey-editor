use super::view::GapPullReasonBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GapPullReasonBadgeModel {
    #[props(into)]
    pub label: String,
}

impl From<&GapPullReasonBadgeView> for GapPullReasonBadgeModel {
    fn from(view: &GapPullReasonBadgeView) -> Self {
        let GapPullReasonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for GapPullReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for GapPullReasonBadgeModel {
    type View = GapPullReasonBadgeView;
}

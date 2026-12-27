use super::view::SwapReasonBadgeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SwapReasonBadgeModel {
    #[props(into)]
    pub label: String,
}

impl From<&SwapReasonBadgeView> for SwapReasonBadgeModel {
    fn from(view: &SwapReasonBadgeView) -> Self {
        let SwapReasonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for SwapReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for SwapReasonBadgeModel {
    type View = SwapReasonBadgeView;
}

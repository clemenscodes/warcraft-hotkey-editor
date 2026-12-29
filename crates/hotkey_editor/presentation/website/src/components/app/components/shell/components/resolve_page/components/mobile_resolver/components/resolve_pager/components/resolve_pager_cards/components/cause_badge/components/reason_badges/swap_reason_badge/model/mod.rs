use super::view::SwapReasonBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SwapReasonBadgeModel {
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

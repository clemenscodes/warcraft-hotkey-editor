use super::view::StuckReasonBadgeView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StuckReasonBadgeModel {
    #[props(into)]
    pub label: String,
}

impl From<&StuckReasonBadgeView> for StuckReasonBadgeModel {
    fn from(view: &StuckReasonBadgeView) -> Self {
        let StuckReasonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for StuckReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for StuckReasonBadgeModel {
    type View = StuckReasonBadgeView;
}

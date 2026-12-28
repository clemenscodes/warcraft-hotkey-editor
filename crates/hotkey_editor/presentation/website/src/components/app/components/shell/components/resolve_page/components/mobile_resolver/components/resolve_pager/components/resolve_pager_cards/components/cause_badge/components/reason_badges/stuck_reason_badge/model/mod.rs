use super::view::StuckReasonBadgeView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct StuckReasonBadgeModel {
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

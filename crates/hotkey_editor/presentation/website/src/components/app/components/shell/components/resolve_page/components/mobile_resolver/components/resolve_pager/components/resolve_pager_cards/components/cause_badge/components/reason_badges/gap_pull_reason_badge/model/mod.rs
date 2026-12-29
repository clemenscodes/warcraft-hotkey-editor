use super::view::GapPullReasonBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct GapPullReasonBadgeModel {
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

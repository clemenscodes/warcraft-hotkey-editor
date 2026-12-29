use super::view::SpillReasonBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SpillReasonBadgeModel {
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

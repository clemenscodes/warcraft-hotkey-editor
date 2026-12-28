use super::view::FightReasonBadgeView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct FightReasonBadgeModel {
    pub label: String,
}

impl From<&FightReasonBadgeView> for FightReasonBadgeModel {
    fn from(view: &FightReasonBadgeView) -> Self {
        let FightReasonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for FightReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for FightReasonBadgeModel {
    type View = FightReasonBadgeView;
}

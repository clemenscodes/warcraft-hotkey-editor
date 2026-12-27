use super::view::FightReasonBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FightReasonBadgeModel {
    #[props(into)]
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

use super::view::CollisionsButtonBadgeView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CollisionsButtonBadgeModel {
    pub label: String,
}

impl From<&CollisionsButtonBadgeView> for CollisionsButtonBadgeModel {
    fn from(view: &CollisionsButtonBadgeView) -> Self {
        let CollisionsButtonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for CollisionsButtonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionsButtonBadgeModel {
    type View = CollisionsButtonBadgeView;
}

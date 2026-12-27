use super::super::super::presentation::FollowerPresentation;
use super::view::AbilityFollowerGhostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityFollowerGhostModel {
    pub presentation: FollowerPresentation,
}

impl From<&AbilityFollowerGhostView> for AbilityFollowerGhostModel {
    fn from(view: &AbilityFollowerGhostView) -> Self {
        let AbilityFollowerGhostView { presentation } = view.clone();
        Self { presentation }
    }
}

impl Layer for AbilityFollowerGhostModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityFollowerGhostModel {
    type View = AbilityFollowerGhostView;
}

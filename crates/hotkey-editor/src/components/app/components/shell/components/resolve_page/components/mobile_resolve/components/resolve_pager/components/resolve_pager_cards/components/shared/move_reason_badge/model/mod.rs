use super::view::MoveReasonBadgeView;
use crate::components::app::components::shell::components::resolve_page::presentation::ReasonKind;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MoveReasonBadgeModel {
    pub kind: ReasonKind,
    #[props(into)]
    pub label: String,
}

impl From<&MoveReasonBadgeView> for MoveReasonBadgeModel {
    fn from(view: &MoveReasonBadgeView) -> Self {
        let MoveReasonBadgeView { kind, label } = view.clone();
        Self { kind, label }
    }
}

impl Layer for MoveReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for MoveReasonBadgeModel {
    type View = MoveReasonBadgeView;
}

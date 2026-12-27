use super::view::AnchorColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct AnchorColumnModel {
    pub move_view: MoveView,
}

impl From<&AnchorColumnView> for AnchorColumnModel {
    fn from(view: &AnchorColumnView) -> Self {
        let AnchorColumnView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for AnchorColumnModel {
    type Layer = PresentationLayer;
}

impl Model for AnchorColumnModel {
    type View = AnchorColumnView;
}

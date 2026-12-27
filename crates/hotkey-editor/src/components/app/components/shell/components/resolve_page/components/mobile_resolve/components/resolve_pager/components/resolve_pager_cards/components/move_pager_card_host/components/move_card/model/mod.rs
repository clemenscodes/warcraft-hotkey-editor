use super::view::MoveCardView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MoveCardModel {
    pub move_view: MoveView,
}

impl From<&MoveCardView> for MoveCardModel {
    fn from(view: &MoveCardView) -> Self {
        let MoveCardView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for MoveCardModel {
    type Layer = PresentationLayer;
}

impl Model for MoveCardModel {
    type View = MoveCardView;
}

use super::view::FightColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::MoveView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FightColumnModel {
    pub move_view: MoveView,
}

impl From<&FightColumnView> for FightColumnModel {
    fn from(view: &FightColumnView) -> Self {
        let FightColumnView { move_view } = view.clone();
        Self { move_view }
    }
}

impl Layer for FightColumnModel {
    type Layer = PresentationLayer;
}

impl Model for FightColumnModel {
    type View = FightColumnView;
}

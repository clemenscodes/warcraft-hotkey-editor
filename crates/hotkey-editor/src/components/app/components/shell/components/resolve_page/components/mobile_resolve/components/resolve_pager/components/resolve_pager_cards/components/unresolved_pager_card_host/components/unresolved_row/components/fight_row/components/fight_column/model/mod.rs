use super::view::FightColumnView;
use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FightColumnModel {
    pub unresolved_view: UnresolvedView,
}

impl From<&FightColumnView> for FightColumnModel {
    fn from(view: &FightColumnView) -> Self {
        let FightColumnView { unresolved_view } = view.clone();
        Self { unresolved_view }
    }
}

impl Layer for FightColumnModel {
    type Layer = PresentationLayer;
}

impl Model for FightColumnModel {
    type View = FightColumnView;
}

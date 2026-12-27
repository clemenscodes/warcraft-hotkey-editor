use super::view::FightRowView;
use crate::components::app::components::shell::components::resolve_page::presentation::UnresolvedView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FightRowModel {
    pub unresolved_view: UnresolvedView,
}

impl From<&FightRowView> for FightRowModel {
    fn from(view: &FightRowView) -> Self {
        let FightRowView { unresolved_view } = view.clone();
        Self { unresolved_view }
    }
}

impl Layer for FightRowModel {
    type Layer = PresentationLayer;
}

impl Model for FightRowModel {
    type View = FightRowView;
}

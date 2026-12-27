use super::view::PositionsContentView;
use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PositionsContentModel {
    pub islands: Vec<IslandView>,
}

impl From<&PositionsContentView> for PositionsContentModel {
    fn from(view: &PositionsContentView) -> Self {
        let PositionsContentView { islands } = view.clone();
        Self { islands }
    }
}

impl Layer for PositionsContentModel {
    type Layer = PresentationLayer;
}

impl Model for PositionsContentModel {
    type View = PositionsContentView;
}

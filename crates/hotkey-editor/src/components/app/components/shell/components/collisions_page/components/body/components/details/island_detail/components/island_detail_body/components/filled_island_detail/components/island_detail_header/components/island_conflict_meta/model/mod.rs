use super::view::IslandConflictMetaView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictMetaModel {
    pub coordinate: GridCoordinate,
    pub count: usize,
}

impl From<&IslandConflictMetaView> for IslandConflictMetaModel {
    fn from(view: &IslandConflictMetaView) -> Self {
        let IslandConflictMetaView { coordinate, count } = view.clone();
        Self { coordinate, count }
    }
}

impl Layer for IslandConflictMetaModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictMetaModel {
    type View = IslandConflictMetaView;
}

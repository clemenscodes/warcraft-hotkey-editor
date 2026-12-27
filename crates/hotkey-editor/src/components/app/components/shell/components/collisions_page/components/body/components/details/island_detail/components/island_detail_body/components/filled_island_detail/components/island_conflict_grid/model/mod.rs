use super::view::IslandConflictGridView;
use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictGridModel {
    pub conflicts: Vec<ConflictView>,
}

impl From<&IslandConflictGridView> for IslandConflictGridModel {
    fn from(view: &IslandConflictGridView) -> Self {
        let IslandConflictGridView { conflicts } = view.clone();
        Self { conflicts }
    }
}

impl Layer for IslandConflictGridModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictGridModel {
    type View = IslandConflictGridView;
}

use super::view::IslandConflictCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictCardModel {
    pub conflict: ConflictView,
}

impl From<&IslandConflictCardView> for IslandConflictCardModel {
    fn from(view: &IslandConflictCardView) -> Self {
        let IslandConflictCardView { conflict } = view.clone();
        Self { conflict }
    }
}

impl Layer for IslandConflictCardModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictCardModel {
    type View = IslandConflictCardView;
}

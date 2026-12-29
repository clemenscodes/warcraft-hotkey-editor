use super::view::IslandConflictCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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

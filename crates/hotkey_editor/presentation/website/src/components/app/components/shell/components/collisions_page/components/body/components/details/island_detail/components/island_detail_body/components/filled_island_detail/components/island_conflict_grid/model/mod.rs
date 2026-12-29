use super::view::IslandConflictGridView;
use crate::components::app::components::shell::components::collisions_page::presentation::ConflictView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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

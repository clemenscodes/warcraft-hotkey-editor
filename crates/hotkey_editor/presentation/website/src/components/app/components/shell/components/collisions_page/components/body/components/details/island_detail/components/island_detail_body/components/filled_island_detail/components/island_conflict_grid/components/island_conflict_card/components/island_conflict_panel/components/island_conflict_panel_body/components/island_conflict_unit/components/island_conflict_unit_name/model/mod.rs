use super::view::IslandConflictUnitNameView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct IslandConflictUnitNameModel {
    pub text: String,
}

impl From<&IslandConflictUnitNameView> for IslandConflictUnitNameModel {
    fn from(view: &IslandConflictUnitNameView) -> Self {
        let IslandConflictUnitNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for IslandConflictUnitNameModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictUnitNameModel {
    type View = IslandConflictUnitNameView;
}

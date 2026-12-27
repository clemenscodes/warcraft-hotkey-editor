use super::view::IslandConflictUnitNameView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictUnitNameModel {
    #[props(into)]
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

use super::view::ConflictAbilityNameView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictAbilityNameModel {
    #[props(into)]
    pub text: String,
}

impl From<&ConflictAbilityNameView> for ConflictAbilityNameModel {
    fn from(view: &ConflictAbilityNameView) -> Self {
        let ConflictAbilityNameView { text } = view.clone();
        Self { text }
    }
}

impl Layer for ConflictAbilityNameModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictAbilityNameModel {
    type View = ConflictAbilityNameView;
}

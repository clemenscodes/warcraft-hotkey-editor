use super::view::ConflictAbilityIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct ConflictAbilityIconModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&ConflictAbilityIconView> for ConflictAbilityIconModel {
    fn from(view: &ConflictAbilityIconView) -> Self {
        let ConflictAbilityIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for ConflictAbilityIconModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictAbilityIconModel {
    type View = ConflictAbilityIconView;
}

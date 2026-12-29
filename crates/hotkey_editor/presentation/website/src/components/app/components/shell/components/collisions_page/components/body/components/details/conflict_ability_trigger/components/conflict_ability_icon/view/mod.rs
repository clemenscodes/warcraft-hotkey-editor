use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictAbilityIconView {
    pub source: Option<String>,
    #[props(into)]
    pub alternative: String,
}

impl Layer for ConflictAbilityIconView {
    type Layer = PresentationLayer;
}

impl View for ConflictAbilityIconView {}

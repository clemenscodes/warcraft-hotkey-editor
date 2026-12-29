use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ConflictAbilityTriggerView {
    pub click_handler: EventHandler<MouseEvent>,
    pub icon_source: Option<String>,
    #[props(into)]
    pub icon_alternative: String,
}

impl Layer for ConflictAbilityTriggerView {
    type Layer = PresentationLayer;
}

impl View for ConflictAbilityTriggerView {}

use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct ClosedHeroLevelTriggerView {
    #[props(into)]
    pub text: String,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for ClosedHeroLevelTriggerView {
    type Layer = PresentationLayer;
}

impl View for ClosedHeroLevelTriggerView {}

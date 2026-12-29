use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelTriggerView {
    #[props(into)]
    pub text: String,
    pub open_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl Layer for HeroLevelTriggerView {
    type Layer = PresentationLayer;
}

impl View for HeroLevelTriggerView {}

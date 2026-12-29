use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelOptionView {
    pub level_index: u32,
    pub close_handler: EventHandler<()>,
}

impl Layer for HeroLevelOptionView {
    type Layer = PresentationLayer;
}

impl View for HeroLevelOptionView {}

use crate::components::app::components::shell::components::collisions_page::presentation::UnitIconView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct HeaderBlockView {
    pub unit: UnitIconView,
    pub count: usize,
}

impl Layer for HeaderBlockView {
    type Layer = PresentationLayer;
}

impl View for HeaderBlockView {}

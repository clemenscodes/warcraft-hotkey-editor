use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct RaceScopePanelView {
    pub departure_state: bool,
}

impl Layer for RaceScopePanelView {
    type Layer = PresentationLayer;
}

impl View for RaceScopePanelView {}

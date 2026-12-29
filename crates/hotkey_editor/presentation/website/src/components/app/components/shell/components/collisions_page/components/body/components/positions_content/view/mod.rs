use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct PositionsContentView {
    pub islands: Vec<IslandView>,
}

impl Layer for PositionsContentView {
    type Layer = PresentationLayer;
}

impl View for PositionsContentView {}

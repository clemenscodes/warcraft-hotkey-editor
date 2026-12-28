use crate::components::app::components::shell::components::collisions_page::presentation::IslandView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct IslandPagerCardHostView {
    pub island: IslandView,
}

impl Layer for IslandPagerCardHostView {
    type Layer = PresentationLayer;
}

impl View for IslandPagerCardHostView {}

use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct CarouselDotsView {
    pub grid_count: usize,
    pub active_grid_index: usize,
}

impl Layer for CarouselDotsView {
    type Layer = PresentationLayer;
}

impl View for CarouselDotsView {}

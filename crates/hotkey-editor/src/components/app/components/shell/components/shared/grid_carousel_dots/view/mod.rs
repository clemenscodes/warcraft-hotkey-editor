use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct GridCarouselDotsView {
    pub grid_count: usize,
    pub active_grid_index: usize,
}

impl Layer for GridCarouselDotsView {
    type Layer = PresentationLayer;
}

impl View for GridCarouselDotsView {}

use super::view::GridCarouselDotsView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GridCarouselDotsModel {
    pub grid_count: usize,
    pub active_grid_index: usize,
}

impl From<&GridCarouselDotsView> for GridCarouselDotsModel {
    fn from(view: &GridCarouselDotsView) -> Self {
        let GridCarouselDotsView {
            grid_count,
            active_grid_index,
        } = view.clone();
        Self {
            grid_count,
            active_grid_index,
        }
    }
}

impl Layer for GridCarouselDotsModel {
    type Layer = PresentationLayer;
}

impl Model for GridCarouselDotsModel {
    type View = GridCarouselDotsView;
}

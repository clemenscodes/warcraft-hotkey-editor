use super::view::CarouselDotsView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CarouselDotsModel {
    pub grid_count: usize,
    pub active_grid_index: usize,
}

impl From<&CarouselDotsView> for CarouselDotsModel {
    fn from(view: &CarouselDotsView) -> Self {
        let CarouselDotsView {
            grid_count,
            active_grid_index,
        } = view.clone();
        Self {
            grid_count,
            active_grid_index,
        }
    }
}

impl Layer for CarouselDotsModel {
    type Layer = PresentationLayer;
}

impl Model for CarouselDotsModel {
    type View = CarouselDotsView;
}

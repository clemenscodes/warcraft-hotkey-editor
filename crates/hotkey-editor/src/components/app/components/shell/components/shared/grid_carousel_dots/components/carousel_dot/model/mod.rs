use super::view::CarouselDotView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CarouselDotModel {
    pub active: bool,
}

impl From<&CarouselDotView> for CarouselDotModel {
    fn from(view: &CarouselDotView) -> Self {
        let CarouselDotView { active } = view.clone();
        Self { active }
    }
}

impl Layer for CarouselDotModel {
    type Layer = PresentationLayer;
}

impl Model for CarouselDotModel {
    type View = CarouselDotView;
}

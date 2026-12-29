use super::view::CarouselDotView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CarouselDotModel {
    pub activity: bool,
}

impl From<&CarouselDotView> for CarouselDotModel {
    fn from(view: &CarouselDotView) -> Self {
        let CarouselDotView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for CarouselDotModel {
    type Layer = PresentationLayer;
}

impl Model for CarouselDotModel {
    type View = CarouselDotView;
}

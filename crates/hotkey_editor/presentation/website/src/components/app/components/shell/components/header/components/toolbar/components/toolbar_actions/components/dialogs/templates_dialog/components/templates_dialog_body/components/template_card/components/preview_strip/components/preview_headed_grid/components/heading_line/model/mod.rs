use super::view::HeadingLineView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HeadingLineModel {
    pub heading: &'static str,
}

impl From<&HeadingLineView> for HeadingLineModel {
    fn from(view: &HeadingLineView) -> Self {
        let HeadingLineView { heading } = view.clone();
        Self { heading }
    }
}

impl Layer for HeadingLineModel {
    type Layer = PresentationLayer;
}

impl Model for HeadingLineModel {
    type View = HeadingLineView;
}

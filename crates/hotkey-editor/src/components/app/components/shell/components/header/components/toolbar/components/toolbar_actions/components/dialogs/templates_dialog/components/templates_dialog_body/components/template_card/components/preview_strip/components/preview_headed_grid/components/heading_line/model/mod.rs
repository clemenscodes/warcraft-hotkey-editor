use super::view::HeadingLineView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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

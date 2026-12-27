use super::view::GridHeadingView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GridHeadingModel {
    pub heading: &'static str,
}

impl From<&GridHeadingView> for GridHeadingModel {
    fn from(view: &GridHeadingView) -> Self {
        let GridHeadingView { heading } = view.clone();
        Self { heading }
    }
}

impl Layer for GridHeadingModel {
    type Layer = PresentationLayer;
}

impl Model for GridHeadingModel {
    type View = GridHeadingView;
}

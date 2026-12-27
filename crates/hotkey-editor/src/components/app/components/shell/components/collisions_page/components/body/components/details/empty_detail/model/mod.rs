use super::view::EmptyDetailView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyDetailModel {
    #[props(into)]
    pub prompt: String,
}

impl From<&EmptyDetailView> for EmptyDetailModel {
    fn from(view: &EmptyDetailView) -> Self {
        let EmptyDetailView { prompt } = view.clone();
        Self { prompt }
    }
}

impl Layer for EmptyDetailModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyDetailModel {
    type View = EmptyDetailView;
}

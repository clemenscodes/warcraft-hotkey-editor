use super::view::EmptyOverrideView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyOverrideModel {
    #[props(into)]
    pub message: String,
}

impl From<&EmptyOverrideView> for EmptyOverrideModel {
    fn from(view: &EmptyOverrideView) -> Self {
        let EmptyOverrideView { message } = view.clone();
        Self { message }
    }
}

impl Layer for EmptyOverrideModel {
    type Layer = PresentationLayer;
}

impl Model for EmptyOverrideModel {
    type View = EmptyOverrideView;
}

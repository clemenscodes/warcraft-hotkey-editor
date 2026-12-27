use super::view::PortraitIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct PortraitIconModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&PortraitIconView> for PortraitIconModel {
    fn from(view: &PortraitIconView) -> Self {
        let PortraitIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for PortraitIconModel {
    type Layer = PresentationLayer;
}

impl Model for PortraitIconModel {
    type View = PortraitIconView;
}

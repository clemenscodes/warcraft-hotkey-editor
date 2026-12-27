use super::view::IconFrameHostView;
use dioxus::prelude::{Asset, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct IconFrameHostModel {
    pub src: Asset,
    #[props(into)]
    pub alt: String,
}

impl From<&IconFrameHostView> for IconFrameHostModel {
    fn from(view: &IconFrameHostView) -> Self {
        let IconFrameHostView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for IconFrameHostModel {
    type Layer = PresentationLayer;
}

impl Model for IconFrameHostModel {
    type View = IconFrameHostView;
}

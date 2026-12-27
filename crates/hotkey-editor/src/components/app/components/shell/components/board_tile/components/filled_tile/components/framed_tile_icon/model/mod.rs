use super::view::FramedTileIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FramedTileIconModel {
    pub src: Option<String>,
    pub alt: String,
}

impl From<&FramedTileIconView> for FramedTileIconModel {
    fn from(view: &FramedTileIconView) -> Self {
        let FramedTileIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for FramedTileIconModel {
    type Layer = PresentationLayer;
}

impl Model for FramedTileIconModel {
    type View = FramedTileIconView;
}

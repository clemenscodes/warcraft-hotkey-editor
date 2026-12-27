use super::view::PortraitFrameView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PortraitFrameModel {
    pub src: Option<String>,
}

impl From<&PortraitFrameView> for PortraitFrameModel {
    fn from(view: &PortraitFrameView) -> Self {
        let PortraitFrameView { src } = view.clone();
        Self { src }
    }
}

impl Layer for PortraitFrameModel {
    type Layer = PresentationLayer;
}

impl Model for PortraitFrameModel {
    type View = PortraitFrameView;
}

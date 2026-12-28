use super::view::IconFrameHostView;
use dioxus::prelude::Asset;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct IconFrameHostModel {
    pub source: Asset,
    pub alternative: String,
}

impl From<&IconFrameHostView> for IconFrameHostModel {
    fn from(view: &IconFrameHostView) -> Self {
        let IconFrameHostView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for IconFrameHostModel {
    type Layer = PresentationLayer;
}

impl Model for IconFrameHostModel {
    type View = IconFrameHostView;
}

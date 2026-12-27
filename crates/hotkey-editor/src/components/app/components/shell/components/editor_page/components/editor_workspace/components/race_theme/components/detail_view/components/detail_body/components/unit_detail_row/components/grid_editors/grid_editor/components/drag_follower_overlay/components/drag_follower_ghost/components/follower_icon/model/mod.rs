use super::view::FollowerIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct FollowerIconModel {
    pub src: String,
    pub alt: String,
}

impl From<&FollowerIconView> for FollowerIconModel {
    fn from(view: &FollowerIconView) -> Self {
        let FollowerIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for FollowerIconModel {
    type Layer = PresentationLayer;
}

impl Model for FollowerIconModel {
    type View = FollowerIconView;
}

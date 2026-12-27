use super::view::StatusIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct StatusIconModel {
    pub icon: &'static str,
}

impl From<&StatusIconView> for StatusIconModel {
    fn from(view: &StatusIconView) -> Self {
        let StatusIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for StatusIconModel {
    type Layer = PresentationLayer;
}

impl Model for StatusIconModel {
    type View = StatusIconView;
}

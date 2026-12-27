use super::view::InfoPopoverView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct InfoPopoverModel {
    pub text: &'static str,
}

impl From<&InfoPopoverView> for InfoPopoverModel {
    fn from(view: &InfoPopoverView) -> Self {
        let InfoPopoverView { text } = view.clone();
        Self { text }
    }
}

impl Layer for InfoPopoverModel {
    type Layer = PresentationLayer;
}

impl Model for InfoPopoverModel {
    type View = InfoPopoverView;
}

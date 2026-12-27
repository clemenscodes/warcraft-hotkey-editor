use super::view::CloseHostView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CloseHostModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&CloseHostView> for CloseHostModel {
    fn from(view: &CloseHostView) -> Self {
        let CloseHostView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for CloseHostModel {
    type Layer = PresentationLayer;
}

impl Model for CloseHostModel {
    type View = CloseHostView;
}

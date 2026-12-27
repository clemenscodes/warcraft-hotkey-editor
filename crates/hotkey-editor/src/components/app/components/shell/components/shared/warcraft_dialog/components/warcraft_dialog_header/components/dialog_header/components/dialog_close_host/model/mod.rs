use super::view::DialogCloseHostView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DialogCloseHostModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&DialogCloseHostView> for DialogCloseHostModel {
    fn from(view: &DialogCloseHostView) -> Self {
        let DialogCloseHostView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for DialogCloseHostModel {
    type Layer = PresentationLayer;
}

impl Model for DialogCloseHostModel {
    type View = DialogCloseHostView;
}

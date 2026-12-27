use super::view::DialogCloseView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct DialogCloseModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&DialogCloseView> for DialogCloseModel {
    fn from(view: &DialogCloseView) -> Self {
        let DialogCloseView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for DialogCloseModel {
    type Layer = PresentationLayer;
}

impl Model for DialogCloseModel {
    type View = DialogCloseView;
}

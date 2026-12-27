use super::view::PopoverBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct PopoverBackdropModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&PopoverBackdropView> for PopoverBackdropModel {
    fn from(view: &PopoverBackdropView) -> Self {
        let PopoverBackdropView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for PopoverBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for PopoverBackdropModel {
    type View = PopoverBackdropView;
}

use super::view::PopoverBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PopoverBackdropModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&PopoverBackdropView> for PopoverBackdropModel {
    fn from(view: &PopoverBackdropView) -> Self {
        let PopoverBackdropView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for PopoverBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for PopoverBackdropModel {
    type View = PopoverBackdropView;
}

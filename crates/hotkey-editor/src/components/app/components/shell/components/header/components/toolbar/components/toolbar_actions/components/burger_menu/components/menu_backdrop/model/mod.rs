use super::view::MenuBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MenuBackdropModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&MenuBackdropView> for MenuBackdropModel {
    fn from(view: &MenuBackdropView) -> Self {
        let MenuBackdropView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for MenuBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for MenuBackdropModel {
    type View = MenuBackdropView;
}

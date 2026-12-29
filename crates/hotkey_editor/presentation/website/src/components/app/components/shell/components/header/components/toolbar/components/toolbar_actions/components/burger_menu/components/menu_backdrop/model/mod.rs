use super::view::MenuBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MenuBackdropModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&MenuBackdropView> for MenuBackdropModel {
    fn from(view: &MenuBackdropView) -> Self {
        let MenuBackdropView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for MenuBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for MenuBackdropModel {
    type View = MenuBackdropView;
}

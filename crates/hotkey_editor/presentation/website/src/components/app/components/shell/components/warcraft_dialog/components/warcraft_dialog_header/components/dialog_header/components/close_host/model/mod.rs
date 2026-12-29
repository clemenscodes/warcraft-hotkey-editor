use super::view::CloseHostView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CloseHostModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&CloseHostView> for CloseHostModel {
    fn from(view: &CloseHostView) -> Self {
        let CloseHostView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for CloseHostModel {
    type Layer = PresentationLayer;
}

impl Model for CloseHostModel {
    type View = CloseHostView;
}

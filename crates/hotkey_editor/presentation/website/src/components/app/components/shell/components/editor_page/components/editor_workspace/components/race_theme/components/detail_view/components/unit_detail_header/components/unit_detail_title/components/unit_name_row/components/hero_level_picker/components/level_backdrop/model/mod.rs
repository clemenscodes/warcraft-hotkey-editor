use super::view::LevelBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct LevelBackdropModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&LevelBackdropView> for LevelBackdropModel {
    fn from(view: &LevelBackdropView) -> Self {
        let LevelBackdropView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for LevelBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for LevelBackdropModel {
    type View = LevelBackdropView;
}

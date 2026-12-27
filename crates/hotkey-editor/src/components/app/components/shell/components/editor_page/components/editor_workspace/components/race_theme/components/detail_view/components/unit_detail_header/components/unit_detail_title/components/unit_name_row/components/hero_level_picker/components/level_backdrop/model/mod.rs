use super::view::LevelBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct LevelBackdropModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&LevelBackdropView> for LevelBackdropModel {
    fn from(view: &LevelBackdropView) -> Self {
        let LevelBackdropView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for LevelBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for LevelBackdropModel {
    type View = LevelBackdropView;
}

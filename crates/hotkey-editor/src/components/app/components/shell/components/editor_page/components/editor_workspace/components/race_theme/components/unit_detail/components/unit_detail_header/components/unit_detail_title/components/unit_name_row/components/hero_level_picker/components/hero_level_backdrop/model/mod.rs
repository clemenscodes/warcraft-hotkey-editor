use super::view::HeroLevelBackdropView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct HeroLevelBackdropModel {
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&HeroLevelBackdropView> for HeroLevelBackdropModel {
    fn from(view: &HeroLevelBackdropView) -> Self {
        let HeroLevelBackdropView { onclick } = view.clone();
        Self { onclick }
    }
}

impl Layer for HeroLevelBackdropModel {
    type Layer = PresentationLayer;
}

impl Model for HeroLevelBackdropModel {
    type View = HeroLevelBackdropView;
}

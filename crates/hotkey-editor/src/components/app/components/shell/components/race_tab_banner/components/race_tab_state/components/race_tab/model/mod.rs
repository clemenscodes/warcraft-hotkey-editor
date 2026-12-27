use super::view::RaceTabView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct RaceTabModel {
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&RaceTabView> for RaceTabModel {
    fn from(view: &RaceTabView) -> Self {
        let RaceTabView {
            label,
            onclick,
            onkeydown,
        } = view.clone();
        Self {
            label,
            onclick,
            onkeydown,
        }
    }
}

impl Layer for RaceTabModel {
    type Layer = PresentationLayer;
}

impl Model for RaceTabModel {
    type View = RaceTabView;
}

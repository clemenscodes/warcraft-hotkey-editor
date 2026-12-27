use super::view::CardIconButtonView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CardIconButtonModel {
    #[props(into)]
    pub title: String,
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub on_click: EventHandler<()>,
}

impl From<&CardIconButtonView> for CardIconButtonModel {
    fn from(view: &CardIconButtonView) -> Self {
        let CardIconButtonView {
            icon,
            title,
            aria_label,
            on_click,
        } = view.clone();
        Self {
            icon,
            title,
            aria_label,
            on_click,
        }
    }
}

impl Layer for CardIconButtonModel {
    type Layer = PresentationLayer;
}

impl Model for CardIconButtonModel {
    type View = CardIconButtonView;
}

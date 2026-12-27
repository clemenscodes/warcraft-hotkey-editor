use super::view::CardIconButtonHostView;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CardIconButtonHostModel {
    #[props(into)]
    pub title: String,
    pub icon: &'static str,
    pub aria_label: &'static str,
    pub on_click: EventHandler<()>,
}

impl From<&CardIconButtonHostView> for CardIconButtonHostModel {
    fn from(view: &CardIconButtonHostView) -> Self {
        let CardIconButtonHostView {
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

impl Layer for CardIconButtonHostModel {
    type Layer = PresentationLayer;
}

impl Model for CardIconButtonHostModel {
    type View = CardIconButtonHostView;
}

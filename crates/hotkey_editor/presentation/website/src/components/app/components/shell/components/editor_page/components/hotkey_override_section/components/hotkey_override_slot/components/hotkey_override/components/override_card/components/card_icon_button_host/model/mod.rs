use super::view::CardIconButtonHostView;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct CardIconButtonHostModel {
    pub title: String,
    pub icon: &'static str,
    pub accessible_label: &'static str,
    pub click_handler: EventHandler<()>,
}

impl From<&CardIconButtonHostView> for CardIconButtonHostModel {
    fn from(view: &CardIconButtonHostView) -> Self {
        let CardIconButtonHostView {
            icon,
            title,
            accessible_label,
            click_handler,
        } = view.clone();
        Self {
            icon,
            title,
            accessible_label,
            click_handler,
        }
    }
}

impl Layer for CardIconButtonHostModel {
    type Layer = PresentationLayer;
}

impl Model for CardIconButtonHostModel {
    type View = CardIconButtonHostView;
}

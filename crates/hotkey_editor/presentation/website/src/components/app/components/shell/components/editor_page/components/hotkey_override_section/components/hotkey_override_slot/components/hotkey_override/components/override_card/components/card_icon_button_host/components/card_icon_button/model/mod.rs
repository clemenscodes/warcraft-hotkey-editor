use super::view::CardIconButtonView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CardIconButtonModel {
    pub title: String,
    pub icon: &'static str,
    pub accessible_label: &'static str,
    pub click_handler: EventHandler<()>,
}

impl From<&CardIconButtonView> for CardIconButtonModel {
    fn from(view: &CardIconButtonView) -> Self {
        let CardIconButtonView {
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

impl Layer for CardIconButtonModel {
    type Layer = PresentationLayer;
}

impl Model for CardIconButtonModel {
    type View = CardIconButtonView;
}

use super::view::ActiveFilterTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveFilterTriggerModel {
    pub count: usize,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&ActiveFilterTriggerView> for ActiveFilterTriggerModel {
    fn from(view: &ActiveFilterTriggerView) -> Self {
        let ActiveFilterTriggerView {
            count,
            click_handler,
        } = view.clone();
        Self {
            count,
            click_handler,
        }
    }
}

impl Layer for ActiveFilterTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveFilterTriggerModel {
    type View = ActiveFilterTriggerView;
}

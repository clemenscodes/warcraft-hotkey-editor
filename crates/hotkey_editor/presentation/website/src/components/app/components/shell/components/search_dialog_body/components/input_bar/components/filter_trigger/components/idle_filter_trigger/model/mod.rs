use super::view::IdleFilterTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct IdleFilterTriggerModel {
    pub count: usize,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&IdleFilterTriggerView> for IdleFilterTriggerModel {
    fn from(view: &IdleFilterTriggerView) -> Self {
        let IdleFilterTriggerView {
            count,
            click_handler,
        } = view.clone();
        Self {
            count,
            click_handler,
        }
    }
}

impl Layer for IdleFilterTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for IdleFilterTriggerModel {
    type View = IdleFilterTriggerView;
}

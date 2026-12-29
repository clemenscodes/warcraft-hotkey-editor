use super::view::FilterTriggerView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FilterTriggerModel {
    pub activity: bool,
    pub count: usize,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&FilterTriggerView> for FilterTriggerModel {
    fn from(view: &FilterTriggerView) -> Self {
        let FilterTriggerView {
            activity,
            count,
            click_handler,
        } = view.clone();
        Self {
            activity,
            count,
            click_handler,
        }
    }
}

impl Layer for FilterTriggerModel {
    type Layer = PresentationLayer;
}

impl Model for FilterTriggerModel {
    type View = FilterTriggerView;
}

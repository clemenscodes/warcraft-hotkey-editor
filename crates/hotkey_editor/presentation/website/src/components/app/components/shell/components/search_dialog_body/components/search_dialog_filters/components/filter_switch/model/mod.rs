use super::view::FilterSwitchView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FilterSwitchModel {
    pub switch_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&FilterSwitchView> for FilterSwitchModel {
    fn from(view: &FilterSwitchView) -> Self {
        let FilterSwitchView {
            switch_state,
            click_handler,
        } = view.clone();
        Self {
            switch_state,
            click_handler,
        }
    }
}

impl Layer for FilterSwitchModel {
    type Layer = PresentationLayer;
}

impl Model for FilterSwitchModel {
    type View = FilterSwitchView;
}

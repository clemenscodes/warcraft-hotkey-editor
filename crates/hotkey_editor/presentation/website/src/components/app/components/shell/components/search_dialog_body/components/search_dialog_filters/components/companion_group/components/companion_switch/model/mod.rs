use super::view::CompanionSwitchView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CompanionSwitchModel {
    pub label: &'static str,
    pub popover_text: &'static str,
    pub switch_state: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&CompanionSwitchView> for CompanionSwitchModel {
    fn from(view: &CompanionSwitchView) -> Self {
        let CompanionSwitchView {
            label,
            popover_text,
            switch_state,
            click_handler,
        } = view.clone();
        Self {
            label,
            popover_text,
            switch_state,
            click_handler,
        }
    }
}

impl Layer for CompanionSwitchModel {
    type Layer = PresentationLayer;
}

impl Model for CompanionSwitchModel {
    type View = CompanionSwitchView;
}

use super::model::RaceTabStateModel;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct RaceTabStatePresentation {
    pub(super) label: String,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) key_press_handler: EventHandler<KeyboardEvent>,
    pub(super) accent_concealment: bool,
}

impl From<&RaceTabStateModel> for RaceTabStatePresentation {
    fn from(props: &RaceTabStateModel) -> Self {
        let label = props.label.clone();
        let click_handler = props.click_handler;
        let key_press_handler = props.key_press_handler;
        let accent_concealment = !props.activity;
        Self {
            label,
            click_handler,
            key_press_handler,
            accent_concealment,
        }
    }
}

impl Layer for RaceTabStatePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for RaceTabStatePresentation {
    type Model = RaceTabStateModel;
}

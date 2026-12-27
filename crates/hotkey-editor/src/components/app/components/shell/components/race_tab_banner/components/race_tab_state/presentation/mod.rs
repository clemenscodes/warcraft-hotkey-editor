use super::model::RaceTabStateModel;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub(super) struct RaceTabStatePresentation {
    pub(super) label: String,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) onkeydown: EventHandler<KeyboardEvent>,
    pub(super) accent_hidden: bool,
}

impl From<&RaceTabStateModel> for RaceTabStatePresentation {
    fn from(props: &RaceTabStateModel) -> Self {
        let label = props.label.clone();
        let onclick = props.onclick;
        let onkeydown = props.onkeydown;
        let accent_hidden = !props.is_active;
        Self {
            label,
            onclick,
            onkeydown,
            accent_hidden,
        }
    }
}

impl Layer for RaceTabStatePresentation {
    type Layer = PresentationLayer;
}

impl Presentation for RaceTabStatePresentation {
    type Model = RaceTabStateModel;
}

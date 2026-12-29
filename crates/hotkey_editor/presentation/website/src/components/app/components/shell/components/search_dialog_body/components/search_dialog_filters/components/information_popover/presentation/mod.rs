use super::model::InformationPopoverModel;
use crate::components::app::components::shell::components::exit_presence::use_exit_presence;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct InformationPopoverPresentation {
    pub(super) text: &'static str,
    pub(super) open_state: bool,
    pub(super) mount_state: bool,
    pub(super) departure_state: bool,
    pub(super) toggle: EventHandler<MouseEvent>,
    pub(super) dismiss: EventHandler<MouseEvent>,
}

pub(super) fn use_information_popover(
    props: &InformationPopoverModel,
) -> InformationPopoverPresentation {
    let text = props.text;
    let mut bubble = use_exit_presence();
    let presence = bubble.presence();
    let open_state = presence.visibility();
    let mount_state = presence.mount_state();
    let departure_state = presence.departure_state();
    let toggle = EventHandler::new(move |event: MouseEvent| {
        event.stop_propagation();
        bubble.toggle();
    });
    let dismiss = EventHandler::new(move |event: MouseEvent| {
        event.stop_propagation();
        bubble.hide_element();
    });
    InformationPopoverPresentation {
        text,
        open_state,
        mount_state,
        departure_state,
        toggle,
        dismiss,
    }
}

impl Layer for InformationPopoverPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for InformationPopoverPresentation {
    type Model = InformationPopoverModel;
}

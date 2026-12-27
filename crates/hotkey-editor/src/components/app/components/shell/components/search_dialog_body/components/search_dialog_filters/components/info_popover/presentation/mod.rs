use super::model::InfoPopoverModel;
use crate::components::app::components::shell::components::exit_presence::use_exit_presence;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub(super) struct InfoPopoverPresentation {
    pub(super) text: &'static str,
    pub(super) is_open: bool,
    pub(super) mount_state: bool,
    pub(super) departure_state: bool,
    pub(super) toggle: EventHandler<MouseEvent>,
    pub(super) dismiss: EventHandler<MouseEvent>,
}

pub(super) fn use_info_popover(props: &InfoPopoverModel) -> InfoPopoverPresentation {
    let text = props.text;
    let mut bubble = use_exit_presence();
    let presence = bubble.presence();
    let is_open = presence.is_shown();
    let mount_state = presence.mount_state();
    let departure_state = presence.departure_state();
    let toggle = EventHandler::new(move |event: MouseEvent| {
        event.stop_propagation();
        bubble.toggle();
    });
    let dismiss = EventHandler::new(move |event: MouseEvent| {
        event.stop_propagation();
        bubble.close();
    });
    InfoPopoverPresentation {
        text,
        is_open,
        mount_state,
        departure_state,
        toggle,
        dismiss,
    }
}

impl Layer for InfoPopoverPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for InfoPopoverPresentation {
    type Model = InfoPopoverModel;
}

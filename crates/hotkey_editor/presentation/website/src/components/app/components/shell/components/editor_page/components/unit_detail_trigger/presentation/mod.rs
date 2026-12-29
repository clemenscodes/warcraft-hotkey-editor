use super::model::UnitDetailTriggerModel;
use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent, use_signal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct UnitDetailTriggerPresentation {
    pub(super) icon_address: Option<String>,
    pub(super) unit_identity: ObjectIdentity,
    pub(super) open_state: bool,
    pub(super) pointer_down_handler: EventHandler<PointerEvent>,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
}

impl Layer for UnitDetailTriggerPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UnitDetailTriggerPresentation {
    type Model = UnitDetailTriggerModel;
}

pub(super) fn use_unit_detail_trigger(
    props: &UnitDetailTriggerModel,
) -> UnitDetailTriggerPresentation {
    let icon_address = props.icon_address.clone();
    let unit_identity = props.unit_identity;
    let open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let pointer_down_handler = toggle.compose_press_handler();
    let click_handler = toggle.compose_click_handler();
    let open_change_handler = toggle.open_change_handler();
    UnitDetailTriggerPresentation {
        icon_address,
        unit_identity,
        open_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    }
}

use super::model::UnitCardModel;
use crate::components::app::components::shell::components::icons::IconAddress;
use crate::services::editor::state::context::use_editor_state;
use crate::services::navigation::context::use_view_navigation;
use crate::services::search_dialog::context::use_search_dialog_dismiss;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, ReadableExt, WritableExt};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;
use hotkey_editor_application::identity::ObjectIdentity;

pub(super) struct UnitCardPresentation {
    pub(super) icon_path: Option<IconAddress>,
    pub(super) display_name: String,
    pub(super) unit_identity: ObjectIdentity,
    pub(super) selection_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) key_press_handler: EventHandler<KeyboardEvent>,
}

pub(super) fn use_unit_card(props: &UnitCardModel) -> UnitCardPresentation {
    let unit_identity = props.unit_identity;
    let unit_kind = props.unit_kind;
    let navigation = use_view_navigation();
    let editor = use_editor_state();
    let selected_unit_identity = navigation.selected_unit_identity();
    let mut selected_slot = editor.selected_slot();
    let mut active_category = editor.active_category();
    let selection_state = *selected_unit_identity.read() == Some(unit_identity);
    let dismiss = use_search_dialog_dismiss();
    let mut open_change = move || {
        navigation.open_unit(unit_identity);
        selected_slot.set(None);
        active_category.set(unit_kind);
        if let Some(dismiss) = dismiss {
            dismiss.dismiss();
        }
    };
    let click_handler = EventHandler::new(move |_event: MouseEvent| open_change());
    let keydown_handler = EventHandler::new(move |event: KeyboardEvent| {
        let key_value = event.data().key().to_string();
        if key_value == " " || key_value == "Enter" {
            event.prevent_default();
            open_change();
        }
    });
    let icon_path = props.icon_path.clone();
    let display_name = props.display_name.clone();
    UnitCardPresentation {
        icon_path,
        display_name,
        unit_identity,
        selection_state,
        click_handler,
        key_press_handler: keydown_handler,
    }
}

impl Layer for UnitCardPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UnitCardPresentation {
    type Model = UnitCardModel;
}

use dioxus::prelude::{Callback, use_context_provider, use_signal};

pub(super) struct SystemHotkeysDialogShell {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
    pub(super) title: String,
}

impl From<&SystemHotkeysDialogPresentation> for SystemHotkeysDialogShell {
    fn from(model: &SystemHotkeysDialogPresentation) -> Self {
        let open_state = model.open_state;
        let open_change_handler = model.open_change_handler;
        let title = String::from("System Hotkeys");
        Self {
            open_state,
            open_change_handler,
            title,
        }
    }
}
use super::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::InventoryDragFollower;
use super::model::SystemHotkeysDialogModel;
use super::state::SystemHotkeysDialogState;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;
use hotkey_editor_application::identity::ObjectIdentity;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

pub(super) struct SystemHotkeysDialogPresentation {
    pub(super) open_state: bool,
    pub(super) open_change_handler: Callback<bool>,
}

impl Layer for SystemHotkeysDialogPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for SystemHotkeysDialogPresentation {
    type Model = SystemHotkeysDialogModel;
}

pub(super) fn use_system_hotkeys_dialog(
    props: &SystemHotkeysDialogModel,
) -> SystemHotkeysDialogPresentation {
    let open_state = props.open_state;
    let open_change_handler = props.open_change_handler;
    let active_category = use_signal(|| SystemHotkeyCategory::Inventory);
    let editing_section = use_signal::<Option<ObjectIdentity>>(|| None);
    let drag_follower = use_signal::<Option<InventoryDragFollower>>(|| None);
    let state = SystemHotkeysDialogState::from((active_category, editing_section, drag_follower));
    use_context_provider(|| state);
    SystemHotkeysDialogPresentation {
        open_state,
        open_change_handler,
    }
}

pub mod components;
mod model;
mod presentation;
pub mod state;
mod view;

pub use view::SystemHotkeysDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::system_hotkeys_dialog_body::SystemHotkeysDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::SystemHotkeysDialogModel;
use presentation::SystemHotkeysDialogShell;
use presentation::use_system_hotkeys_dialog;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysDialog(props: SystemHotkeysDialogView) -> Element {
    let model = SystemHotkeysDialogModel::from(&props);
    let model = use_system_hotkeys_dialog(&model);
    let SystemHotkeysDialogShell {
        open_state,
        open_change_handler,
        title,
    } = SystemHotkeysDialogShell::from(&model);
    let body = SystemHotkeysDialogBodyView;
    rsx! {
        WarcraftDialog::<SystemHotkeysDialogBodyView,EmptyRegion> {
            title,
            body,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(SystemHotkeysDialog);

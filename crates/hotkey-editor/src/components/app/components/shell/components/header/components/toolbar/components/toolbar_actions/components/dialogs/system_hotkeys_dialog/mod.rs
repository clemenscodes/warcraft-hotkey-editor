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
pub fn SystemHotkeysDialog(props: SystemHotkeysDialogModel) -> Element {
    let model = use_system_hotkeys_dialog(&props);
    let SystemHotkeysDialogShell {
        open,
        on_open_change,
        title,
    } = SystemHotkeysDialogShell::from(&model);
    let body = SystemHotkeysDialogBodyView;
    rsx! {
        WarcraftDialog::<SystemHotkeysDialogBodyView,EmptyRegion> {
            title,
            body,
            open,
            on_open_change,
        }
    }
}

assert_component!(SystemHotkeysDialog);

pub mod components;
mod model;
mod view;

pub use view::SystemHotkeysListEntryView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::list_view::components::system_hotkeys_list_entry::components::key_capture::KeyCapture;
use components::system_hotkeys_list_entry_label::SystemHotkeysListEntryLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SystemHotkeysListEntryModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysListEntry(props: SystemHotkeysListEntryView) -> Element {
    let model = SystemHotkeysListEntryModel::from(&props);
    let text = model.comment.clone();
    let section_identity = model.section_identity;
    rsx! {
        li {
            class: CLASS,
            SystemHotkeysListEntryLabel {
                text,
            }
            KeyCapture {
                section_identity,
            }
        }
    }
}

assert_component!(SystemHotkeysListEntry);

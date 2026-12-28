use dioxus::prelude::ReadableExt;
pub mod components;
mod model;
mod view;

pub use view::ListViewView;
mod style;

use crate::services::game_reference::use_game_reference;
use components::system_hotkeys_list_entry::SystemHotkeysListEntry;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ListViewModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ListView(props: ListViewView) -> Element {
    let model = ListViewModel::from(&props);
    let category = model.category;
    let game_reference = use_game_reference();
    let reference_guard = game_reference.read();
    let entries = category.select_hotkeys(reference_guard.catalog().system_hotkeys());
    rsx! {
        ul {
            class: CLASS,
            for entry in entries {
                SystemHotkeysListEntry {
                    key: "{entry.section()}",
                    section_identity: entry.section(),
                    comment: entry.comment().to_string(),
                }
            }
        }
    }
}

assert_component!(ListView);

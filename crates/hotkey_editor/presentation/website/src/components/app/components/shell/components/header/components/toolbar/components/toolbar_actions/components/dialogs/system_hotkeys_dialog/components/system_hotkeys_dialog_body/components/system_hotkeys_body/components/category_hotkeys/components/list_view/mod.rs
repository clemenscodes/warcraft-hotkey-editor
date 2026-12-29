use dioxus::prelude::ReadableExt;
pub mod components;
mod model;
mod view;

pub use view::ListViewView;
mod style;

use crate::services::editor::model::use_editor_model;
use components::system_hotkeys_list_entry::SystemHotkeysListEntry;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::game::query::SystemHotkeysQuery;
use model::ListViewModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ListView(props: ListViewView) -> Element {
    let model = ListViewModel::from(&props);
    let category = model.category;
    let editor_model = use_editor_model();
    let key_guide = editor_model.read().key_guide();
    let system_hotkeys = key_guide.resolve_query(SystemHotkeysQuery);
    let entries = category.select_hotkeys(&system_hotkeys);
    rsx! {
        ul {
            class: CLASS,
            for entry in entries {
                SystemHotkeysListEntry {
                    key: "{entry.section}",
                    section_identity: entry.section,
                    comment: entry.comment.to_string(),
                }
            }
        }
    }
}

assert_component!(ListView);

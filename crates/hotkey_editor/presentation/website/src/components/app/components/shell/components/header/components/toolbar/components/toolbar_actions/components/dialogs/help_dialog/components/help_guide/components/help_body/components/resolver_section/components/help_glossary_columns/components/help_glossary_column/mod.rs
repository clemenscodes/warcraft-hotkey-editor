pub mod components;
mod model;
mod view;

pub use view::HelpGlossaryColumnView;
mod style;

use components::help_glossary_entry::HelpGlossaryEntry;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpGlossaryColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpGlossaryColumn(props: HelpGlossaryColumnView) -> Element {
    let model = HelpGlossaryColumnModel::from(&props);
    let entries = model.entries;
    rsx! {
        div {
            class: CLASS,
            for (index, item) in entries.iter().copied().enumerate() {
                HelpGlossaryEntry {
                    key: "{index}",
                    item,
                }
            }
        }
    }
}

assert_component!(HelpGlossaryColumn);

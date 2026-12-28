pub mod components;
mod model;
mod view;

pub use view::HelpGlossaryColumnsView;
mod style;

use components::help_glossary_column::HelpGlossaryColumn;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpGlossaryColumnsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpGlossaryColumns(props: HelpGlossaryColumnsView) -> Element {
    let model = HelpGlossaryColumnsModel::from(&props);
    rsx! {
        div {
            class: CLASS,
            for (index, entries) in model.columns.iter().copied().enumerate() {
                HelpGlossaryColumn {
                    key: "{index}",
                    entries,
                }
            }
        }
    }
}

assert_component!(HelpGlossaryColumns);

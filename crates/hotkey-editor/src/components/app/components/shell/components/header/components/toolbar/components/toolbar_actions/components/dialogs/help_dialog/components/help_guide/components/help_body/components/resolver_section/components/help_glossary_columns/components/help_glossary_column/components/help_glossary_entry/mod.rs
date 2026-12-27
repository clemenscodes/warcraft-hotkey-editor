pub mod components;
mod model;
mod view;

pub use view::HelpGlossaryEntryView;
mod style;

use components::body_text::BodyText;
use components::help_term::HelpTerm;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpGlossaryEntryModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpGlossaryEntry(props: HelpGlossaryEntryModel) -> Element {
    let item = props.item;
    let term = item.term();
    let description = item.description();
    rsx! {
        div {
            class: CLASS,
            HelpTerm {
                term,
            }
            BodyText {
                text: description,
            }
        }
    }
}

assert_component!(HelpGlossaryEntry);

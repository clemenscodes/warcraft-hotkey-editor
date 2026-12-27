mod model;
mod view;

mod style;

use super::regen_mark::RegenMark;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RegenConditionNoteModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RegenConditionNote(props: RegenConditionNoteModel) -> Element {
    let regen_type = props.regen.regeneration_type();
    let Some(mark) = RegenMark::for_regen_type(regen_type) else {
        return rsx! {};
    };
    let icon = mark.icon();
    let meaning = mark.meaning();
    rsx! {
        p {
            class: CLASS,
            span {
                aria_hidden: "true",
                dangerous_inner_html: icon,
            }
            {meaning}
        }
    }
}

assert_component!(RegenConditionNote);

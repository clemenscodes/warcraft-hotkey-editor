mod model;
mod view;

mod style;

use super::condition_mark::RegenerationMark;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RegenerationConditionNoteModel;
use style::CLASS;
use tw_macro::assert_component;
use view::RegenerationConditionNoteView;

#[component]
pub fn RegenerationConditionNote(props: RegenerationConditionNoteView) -> Element {
    let model = RegenerationConditionNoteModel::from(&props);
    let regeneration_type = model.regeneration.regeneration_type();
    let Some(mark) = RegenerationMark::resolve_condition(regeneration_type) else {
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

assert_component!(RegenerationConditionNote);

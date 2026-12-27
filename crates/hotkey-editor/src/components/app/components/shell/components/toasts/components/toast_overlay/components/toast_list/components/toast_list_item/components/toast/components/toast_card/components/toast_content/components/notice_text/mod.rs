mod model;
mod view;

pub use view::NoticeTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NoticeTextModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NoticeText(props: NoticeTextModel) -> Element {
    let Some(description) = props.description else {
        return rsx! {};
    };
    rsx! {
        div {
            class: CLASS,
            {description}
        }
    }
}

assert_component!(NoticeText);

mod model;
mod view;

pub use view::NoticeTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NoticeTextModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NoticeText(props: NoticeTextView) -> Element {
    let model = NoticeTextModel::from(&props);
    let Some(description) = model.description else {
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

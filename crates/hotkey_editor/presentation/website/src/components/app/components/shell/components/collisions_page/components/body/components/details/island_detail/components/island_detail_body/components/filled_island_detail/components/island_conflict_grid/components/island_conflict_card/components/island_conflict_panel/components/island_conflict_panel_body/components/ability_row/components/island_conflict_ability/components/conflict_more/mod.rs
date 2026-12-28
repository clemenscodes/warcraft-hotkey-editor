mod data;
mod model;
mod view;

pub use view::ConflictMoreView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictMoreModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictMore(props: ConflictMoreView) -> Element {
    let model = ConflictMoreModel::from(&props);
    let count = model.count;
    let click_handler = model.click_handler;
    let more_label = data::MORE_LABEL;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            "+{count} {more_label}"
        }
    }
}

assert_component!(ConflictMore);

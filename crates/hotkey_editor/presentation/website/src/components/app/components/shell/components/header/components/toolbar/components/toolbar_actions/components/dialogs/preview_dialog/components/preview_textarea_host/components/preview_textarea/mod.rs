mod model;
mod view;

pub use view::PreviewTextareaView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PreviewTextareaModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PreviewTextarea(props: PreviewTextareaView) -> Element {
    let model = PreviewTextareaModel::from(&props);
    let text = model.text;
    rsx! {
        textarea {
            class: CLASS,
            readonly: true,
            spellcheck: false,
            wrap: "off",
            value: "{text}",
        }
    }
}

assert_component!(PreviewTextarea);

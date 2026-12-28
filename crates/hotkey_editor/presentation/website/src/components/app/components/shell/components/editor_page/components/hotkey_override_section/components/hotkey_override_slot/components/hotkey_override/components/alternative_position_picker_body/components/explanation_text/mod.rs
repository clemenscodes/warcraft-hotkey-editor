mod model;
mod view;

pub use view::ExplanationTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::ExplanationTextModel;

#[component]
pub fn ExplanationText(props: ExplanationTextView) -> Element {
    let model = ExplanationTextModel::from(&props);
    let text = model.text;
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ExplanationText);

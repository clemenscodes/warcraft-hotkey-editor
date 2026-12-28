mod model;
mod view;

pub use view::BodyTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BodyTextModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BodyText(props: BodyTextView) -> Element {
    let model = BodyTextModel::from(&props);
    let text = model.text.clone();
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(BodyText);

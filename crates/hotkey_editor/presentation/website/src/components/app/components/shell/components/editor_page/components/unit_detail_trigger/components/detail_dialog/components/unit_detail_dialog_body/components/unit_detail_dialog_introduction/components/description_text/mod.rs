mod model;
mod view;

pub use view::DescriptionTextView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::DescriptionTextModel;

#[component]
pub fn DescriptionText(props: DescriptionTextView) -> Element {
    let model = DescriptionTextModel::from(&props);
    let text = model.text;
    rsx! {
        p {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(DescriptionText);

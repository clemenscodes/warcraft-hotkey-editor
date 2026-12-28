mod model;
mod view;

pub use view::KindLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::KindLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn KindLabel(props: KindLabelView) -> Element {
    let model = KindLabelModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(KindLabel);

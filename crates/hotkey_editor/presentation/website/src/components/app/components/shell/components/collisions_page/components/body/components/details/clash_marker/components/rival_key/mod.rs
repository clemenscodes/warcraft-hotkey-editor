mod model;
mod view;

pub use view::RivalKeyView;
mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RivalKeyModel;
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn RivalKey(props: RivalKeyView) -> Element {
    let model = RivalKeyModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(RivalKey);

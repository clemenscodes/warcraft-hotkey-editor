mod model;
mod view;

pub use view::LinkMoveNameView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LinkMoveNameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LinkMoveName(props: LinkMoveNameView) -> Element {
    let model = LinkMoveNameModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(LinkMoveName);

mod model;
mod view;

pub use view::CollisionKindTabCountView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionKindTabCountModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionKindTabCount(props: CollisionKindTabCountView) -> Element {
    let model = CollisionKindTabCountModel::from(&props);
    let count = model.count;
    rsx! {
        span {
            class: CLASS,
            "{count}"
        }
    }
}

assert_component!(CollisionKindTabCount);

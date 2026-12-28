mod data;
mod model;
mod presentation;
mod view;

pub use view::CollisionCountView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionCountModel;
use presentation::CollisionCountPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionCount(props: CollisionCountView) -> Element {
    let model = CollisionCountModel::from(&props);
    let CollisionCountPresentation { count, noun } = CollisionCountPresentation::from(&model);
    rsx! {
        span {
            class: CLASS,
            "{count} {noun}"
        }
    }
}

assert_component!(CollisionCount);

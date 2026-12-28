mod model;
mod view;

pub use view::CollisionsButtonBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CollisionsButtonBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionsButtonBadge(props: CollisionsButtonBadgeView) -> Element {
    let model = CollisionsButtonBadgeModel::from(&props);
    let label = model.label;
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            {label}
        }
    }
}

assert_component!(CollisionsButtonBadge);

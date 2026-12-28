mod model;
mod view;

pub use view::SelectionBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SelectionBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SelectionBadge(props: SelectionBadgeView) -> Element {
    let model = SelectionBadgeModel::from(&props);
    let count = model.count;
    rsx! {
        span {
            class: CLASS,
            "{count}"
        }
    }
}

assert_component!(SelectionBadge);

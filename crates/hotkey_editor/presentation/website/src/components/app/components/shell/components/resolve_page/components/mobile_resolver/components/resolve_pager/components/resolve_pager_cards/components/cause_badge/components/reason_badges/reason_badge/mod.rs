mod model;
mod view;

pub use view::ReasonBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ReasonBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ReasonBadge(props: ReasonBadgeView) -> Element {
    let model = ReasonBadgeModel::from(&props);
    let label = model.label;
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(ReasonBadge);

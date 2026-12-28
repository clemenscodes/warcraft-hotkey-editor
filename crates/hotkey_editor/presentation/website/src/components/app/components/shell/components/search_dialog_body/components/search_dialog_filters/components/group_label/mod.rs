mod model;
mod view;

pub use view::GroupLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GroupLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GroupLabel(props: GroupLabelView) -> Element {
    let model = GroupLabelModel::from(&props);
    let label = model.label;
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(GroupLabel);

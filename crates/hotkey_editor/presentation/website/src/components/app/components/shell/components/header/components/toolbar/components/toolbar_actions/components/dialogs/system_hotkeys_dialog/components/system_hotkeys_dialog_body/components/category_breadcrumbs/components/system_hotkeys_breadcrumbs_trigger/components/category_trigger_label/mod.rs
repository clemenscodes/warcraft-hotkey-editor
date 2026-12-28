mod model;
mod view;

pub use view::CategoryTriggerLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CategoryTriggerLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CategoryTriggerLabel(props: CategoryTriggerLabelView) -> Element {
    let model = CategoryTriggerLabelModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(CategoryTriggerLabel);

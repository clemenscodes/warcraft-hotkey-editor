mod model;
mod style;
mod view;

pub use view::TierLabelView;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TierLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TierLabel(props: TierLabelView) -> Element {
    let model = TierLabelModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(TierLabel);

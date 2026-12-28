mod model;
mod view;

pub use view::ActiveStatisticValueView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveStatisticValueModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveStatisticValue(props: ActiveStatisticValueView) -> Element {
    let model = ActiveStatisticValueModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ActiveStatisticValue);

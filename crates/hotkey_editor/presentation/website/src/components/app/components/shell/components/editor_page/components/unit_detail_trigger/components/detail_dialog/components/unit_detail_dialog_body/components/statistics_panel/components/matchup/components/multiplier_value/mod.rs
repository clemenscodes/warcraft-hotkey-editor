mod model;
mod view;

pub use view::MultiplierValueView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MultiplierValueModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MultiplierValue(props: MultiplierValueView) -> Element {
    let model = MultiplierValueModel::from(&props);
    let percent = model.multiplier * 100.0;
    rsx! {
        span {
            class: CLASS,
            "{percent:.0}%"
        }
    }
}

assert_component!(MultiplierValue);

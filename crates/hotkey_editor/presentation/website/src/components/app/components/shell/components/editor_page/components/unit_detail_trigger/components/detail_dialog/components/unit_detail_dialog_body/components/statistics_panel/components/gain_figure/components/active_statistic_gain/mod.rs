mod model;
mod view;

pub use view::ActiveStatisticGainView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveStatisticGainModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveStatisticGain(props: ActiveStatisticGainView) -> Element {
    let model = ActiveStatisticGainModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ActiveStatisticGain);

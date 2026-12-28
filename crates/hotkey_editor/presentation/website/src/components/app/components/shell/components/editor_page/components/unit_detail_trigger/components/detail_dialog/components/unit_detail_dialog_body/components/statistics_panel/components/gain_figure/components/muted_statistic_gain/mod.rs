mod model;
mod view;

pub use view::MutedStatisticGainView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MutedStatisticGainModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MutedStatisticGain(props: MutedStatisticGainView) -> Element {
    let model = MutedStatisticGainModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(MutedStatisticGain);

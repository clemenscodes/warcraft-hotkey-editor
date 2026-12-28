mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MutedManaRegenerationGainModel;
use style::CLASS;
use tw_macro::assert_component;
use view::MutedManaRegenerationGainView;

#[component]
pub fn MutedManaRegenerationGain(props: MutedManaRegenerationGainView) -> Element {
    let model = MutedManaRegenerationGainModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(MutedManaRegenerationGain);

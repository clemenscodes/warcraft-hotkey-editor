mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveManaRegenerationGainModel;
use style::CLASS;
use tw_macro::assert_component;
use view::ActiveManaRegenerationGainView;

#[component]
pub fn ActiveManaRegenerationGain(props: ActiveManaRegenerationGainView) -> Element {
    let model = ActiveManaRegenerationGainModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(ActiveManaRegenerationGain);

mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MutedManaValueModel;
use style::CLASS;
use tw_macro::assert_component;
use view::MutedManaValueView;

#[component]
pub fn MutedManaValue(props: MutedManaValueView) -> Element {
    let model = MutedManaValueModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(MutedManaValue);

mod model;
mod view;

pub use view::HeroLevelTriggerNumberView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HeroLevelTriggerNumberModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HeroLevelTriggerNumber(props: HeroLevelTriggerNumberModel) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(HeroLevelTriggerNumber);

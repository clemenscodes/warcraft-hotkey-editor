mod model;
mod view;

pub use view::ActiveHeroLevelOptionView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveHeroLevelOptionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveHeroLevelOption(props: ActiveHeroLevelOptionModel) -> Element {
    let label = props.label;
    let onclick = props.onclick;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick,
            {label}
        }
    }
}

assert_component!(ActiveHeroLevelOption);

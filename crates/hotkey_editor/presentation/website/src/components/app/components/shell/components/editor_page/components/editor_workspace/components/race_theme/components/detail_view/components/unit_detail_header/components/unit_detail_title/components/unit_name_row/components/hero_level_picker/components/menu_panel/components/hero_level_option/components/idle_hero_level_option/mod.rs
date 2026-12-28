mod model;
mod view;

pub use view::IdleHeroLevelOptionView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IdleHeroLevelOptionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IdleHeroLevelOption(props: IdleHeroLevelOptionView) -> Element {
    let model = IdleHeroLevelOptionModel::from(&props);
    let label = model.label;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            {label}
        }
    }
}

assert_component!(IdleHeroLevelOption);

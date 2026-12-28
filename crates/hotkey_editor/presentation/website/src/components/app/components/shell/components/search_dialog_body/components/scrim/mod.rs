mod model;
mod view;

pub use view::ScrimView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ScrimModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn Scrim(props: ScrimView) -> Element {
    let model = ScrimModel::from(&props);
    let click_handler = model.click_handler;
    let departure_state = model.departure_state;
    rsx! {
        div {
            class: CLASS,
            role: "button",
            aria_label: "Close filters",
            aria_hidden: departure_state,
            tabindex: "-1",
            onclick: click_handler,
        }
    }
}

assert_component!(Scrim);

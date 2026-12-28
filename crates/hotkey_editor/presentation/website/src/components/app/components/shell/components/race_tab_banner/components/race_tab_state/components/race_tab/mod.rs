pub mod components;
mod model;
mod view;

pub use view::RaceTabView;
mod style;

use components::race_tab_label::RaceTabLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RaceTabModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceTab(props: RaceTabView) -> Element {
    let model = RaceTabModel::from(&props);
    let label = model.label;
    let click_handler = model.click_handler;
    let key_press_handler = model.key_press_handler;
    rsx! {
        button {
            class: CLASS,
            onclick: click_handler,
            onkeydown: key_press_handler,
            RaceTabLabel {
                label,
            }
        }
    }
}

assert_component!(RaceTab);

pub mod components;
mod model;
mod view;

pub use view::HotkeyPagerCardHostView;
mod style;

use components::hotkey_pager_card::HotkeyPagerCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyPagerCardHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyPagerCardHost(props: HotkeyPagerCardHostView) -> Element {
    let model = HotkeyPagerCardHostModel::from(&props);
    let unit = model.unit;
    rsx! {
        div {
            class: CLASS,
            HotkeyPagerCard {
                unit,
            }
        }
    }
}

assert_component!(HotkeyPagerCardHost);

pub mod components;
mod model;
mod view;

pub use view::HotkeyUnitRowIconHostView;
mod style;

use components::hotkey_unit_row_icon::HotkeyUnitRowIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyUnitRowIconHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyUnitRowIconHost(props: HotkeyUnitRowIconHostView) -> Element {
    let model = HotkeyUnitRowIconHostModel::from(&props);
    let content = model.icon_address.map(|source| {
        let icon_address = Some(source);
        let alternative = model.alternative;
        rsx! {
            div {
                class: CLASS,
                HotkeyUnitRowIcon {
                    icon_address,
                    alternative,
                }
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(HotkeyUnitRowIconHost);

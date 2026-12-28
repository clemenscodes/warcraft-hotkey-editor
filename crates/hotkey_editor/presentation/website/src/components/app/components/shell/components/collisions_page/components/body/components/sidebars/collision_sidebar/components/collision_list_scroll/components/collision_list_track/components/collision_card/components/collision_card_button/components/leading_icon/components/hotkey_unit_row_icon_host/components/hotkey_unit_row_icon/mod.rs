mod model;
mod view;

pub use view::HotkeyUnitRowIconView;
mod style;

use crate::components::app::components::shell::components::framed_icon::{FramedIcon, IconRadius};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyUnitRowIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyUnitRowIcon(props: HotkeyUnitRowIconView) -> Element {
    let model = HotkeyUnitRowIconModel::from(&props);
    let content = model.icon_address.map(|source| {
        let source = Some(source);
        let alternative = model.alternative;
        let radius = IconRadius::Control;
        rsx! {
            div {
                class: CLASS,
                FramedIcon {
                    source,
                    alternative,
                    radius,
                    hover_glow: false,
                    placeholder: false,
                }
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(HotkeyUnitRowIcon);

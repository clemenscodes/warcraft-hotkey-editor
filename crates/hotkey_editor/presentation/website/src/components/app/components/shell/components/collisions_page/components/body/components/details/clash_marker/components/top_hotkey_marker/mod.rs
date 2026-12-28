mod model;
mod view;

pub use view::TopHotkeyMarkerView;
mod style;

use super::rival_key::RivalKey;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TopHotkeyMarkerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TopHotkeyMarker(props: TopHotkeyMarkerView) -> Element {
    let model = TopHotkeyMarkerModel::from(&props);
    let label = model.label;
    rsx! {
        span {
            class: CLASS,
            RivalKey {
                text: label,
            }
        }
    }
}

assert_component!(TopHotkeyMarker);

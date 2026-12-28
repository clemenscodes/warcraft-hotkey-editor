mod model;
mod view;

pub use view::InlineHotkeyMarkerView;
mod style;

use super::rival_key::RivalKey;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InlineHotkeyMarkerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InlineHotkeyMarker(props: InlineHotkeyMarkerView) -> Element {
    let model = InlineHotkeyMarkerModel::from(&props);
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

assert_component!(InlineHotkeyMarker);

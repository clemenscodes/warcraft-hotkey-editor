mod model;
mod view;

pub use view::ConflictHotkeyBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictHotkeyBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictHotkeyBadge(props: ConflictHotkeyBadgeModel) -> Element {
    let label = props.letter.to_string();
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(ConflictHotkeyBadge);

mod model;
mod view;

pub use view::ConflictHotkeyBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictHotkeyBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictHotkeyBadge(props: ConflictHotkeyBadgeView) -> Element {
    let model = ConflictHotkeyBadgeModel::from(&props);
    let label = model.letter.to_string();
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(ConflictHotkeyBadge);

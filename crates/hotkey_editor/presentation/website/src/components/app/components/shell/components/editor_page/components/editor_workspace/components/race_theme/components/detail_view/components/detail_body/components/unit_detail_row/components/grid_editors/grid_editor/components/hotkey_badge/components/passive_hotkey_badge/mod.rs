mod model;
mod view;

pub use view::PassiveHotkeyBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PassiveHotkeyBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PassiveHotkeyBadge(props: PassiveHotkeyBadgeView) -> Element {
    let model = PassiveHotkeyBadgeModel::from(&props);
    let label = model.letter.to_string();
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(PassiveHotkeyBadge);

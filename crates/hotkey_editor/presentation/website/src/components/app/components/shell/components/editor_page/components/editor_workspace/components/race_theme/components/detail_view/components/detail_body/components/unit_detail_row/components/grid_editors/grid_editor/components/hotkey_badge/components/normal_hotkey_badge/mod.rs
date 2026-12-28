mod model;
mod view;

pub use view::NormalHotkeyBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NormalHotkeyBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NormalHotkeyBadge(props: NormalHotkeyBadgeView) -> Element {
    let model = NormalHotkeyBadgeModel::from(&props);
    let label = model.letter.to_string();
    rsx! {
        span {
            class: CLASS,
            {label}
        }
    }
}

assert_component!(NormalHotkeyBadge);

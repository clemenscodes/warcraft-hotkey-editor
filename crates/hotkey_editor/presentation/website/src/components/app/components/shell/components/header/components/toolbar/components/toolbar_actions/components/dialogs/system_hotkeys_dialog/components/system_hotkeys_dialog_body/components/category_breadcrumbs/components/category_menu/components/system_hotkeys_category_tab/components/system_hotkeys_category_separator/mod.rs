mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysCategorySeparator() -> Element {
    rsx! {
        span {
            class: CLASS,
            "\u{203A}"
        }
    }
}

assert_component!(SystemHotkeysCategorySeparator);

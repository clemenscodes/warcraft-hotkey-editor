mod model;
mod view;

pub use view::HotkeyOverrideEmptyView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use style::CLASS;
use tw_macro::assert_component;

use model::HotkeyOverrideEmptyModel;

#[component]
pub fn HotkeyOverrideEmpty(props: HotkeyOverrideEmptyModel) -> Element {
    let message = props.message;
    rsx! {
        div {
            class: CLASS,
            p {


                {message}
            }
        }
    }
}

assert_component!(HotkeyOverrideEmpty);

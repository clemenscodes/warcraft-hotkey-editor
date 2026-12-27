mod model;
mod presentation;
mod view;

pub use view::ToggleButtonView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToggleButtonModel;
use presentation::ToggleButtonPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToggleButton(props: ToggleButtonModel) -> Element {
    let ToggleButtonPresentation {
        label,
        title,
        press_label,
        onclick,
        onkeydown,
    } = ToggleButtonPresentation::from(&props);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_pressed: press_label,
            title,
            onclick,
            onkeydown,
            {label}
        }
    }
}

assert_component!(ToggleButton);

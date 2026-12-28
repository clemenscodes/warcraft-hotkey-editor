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
pub fn ToggleButton(props: ToggleButtonView) -> Element {
    let model = ToggleButtonModel::from(&props);
    let ToggleButtonPresentation {
        label,
        title,
        press_label,
        click_handler,
        key_press_handler,
    } = ToggleButtonPresentation::from(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_pressed: press_label,
            title,
            onclick: click_handler,
            onkeydown: key_press_handler,
            {label}
        }
    }
}

assert_component!(ToggleButton);

mod model;
mod view;

pub use view::InteractiveSurfaceView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_button_icon::ToolbarButtonIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InteractiveSurfaceModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InteractiveSurface(props: InteractiveSurfaceModel) -> Element {
    let icon = props.icon;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: props.aria_label,
            aria_haspopup: props.aria_haspopup,
            aria_expanded: props.expansion_state,
            aria_pressed: props.press_state,
            disabled: props.lock_state,
            onclick: props.onclick,
            ToolbarButtonIcon {
                icon,
            }
        }
    }
}

assert_component!(InteractiveSurface);

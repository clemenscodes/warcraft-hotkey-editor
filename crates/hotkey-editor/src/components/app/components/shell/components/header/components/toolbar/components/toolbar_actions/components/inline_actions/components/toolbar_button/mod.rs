mod model;
mod view;

pub use view::ToolbarButtonView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_button_surface::{
    SurfaceState, ToolbarButtonSurface,
};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToolbarButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToolbarButton(props: ToolbarButtonModel) -> Element {
    let icon = props.icon;
    let aria_label = props.aria_label;
    let state = SurfaceState::Interactive;
    let lock_state = props.lock_state;
    let aria_haspopup = props.aria_haspopup;
    let expansion_state = props.expansion_state;
    let press_state = props.press_state;
    let onclick = props.onclick;
    rsx! {
        div {
            class: CLASS,
            ToolbarButtonSurface {
                icon,
                aria_label,
                state,
                lock_state,
                aria_haspopup,
                expansion_state,
                press_state,
                onclick,
            }
        }
    }
}

assert_component!(ToolbarButton);

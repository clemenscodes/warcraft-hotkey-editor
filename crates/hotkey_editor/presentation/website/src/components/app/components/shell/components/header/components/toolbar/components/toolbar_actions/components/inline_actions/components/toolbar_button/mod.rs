mod model;
mod view;

pub use view::ToolbarButtonView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::surface_button::{
    SurfaceState, SurfaceButton,
};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToolbarButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToolbarButton(props: ToolbarButtonView) -> Element {
    let model = ToolbarButtonModel::from(&props);
    let icon = model.icon;
    let accessible_label = model.accessible_label;
    let state = SurfaceState::Interaction;
    let lock_state = model.lock_state;
    let popup_kind = model.popup_kind;
    let expansion_state = model.expansion_state;
    let press_state = model.press_state;
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            SurfaceButton {
                icon,
                accessible_label,
                state,
                lock_state,
                popup_kind,
                expansion_state,
                press_state,
                click_handler,
            }
        }
    }
}

assert_component!(ToolbarButton);

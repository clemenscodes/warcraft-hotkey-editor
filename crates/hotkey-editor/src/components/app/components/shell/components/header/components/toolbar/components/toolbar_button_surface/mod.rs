pub mod components;
mod model;
mod view;

pub use view::ToolbarButtonSurfaceView;
mod state;

use components::attention_surface::AttentionSurface;
use components::clear_surface::ClearSurface;
use components::interactive_surface::InteractiveSurface;
use dioxus::prelude::{Element, component, rsx};
use model::ToolbarButtonSurfaceModel;
pub use state::SurfaceState;
use tw_macro::assert_component;

#[component]
pub fn ToolbarButtonSurface(props: ToolbarButtonSurfaceModel) -> Element {
    let icon = props.icon;
    let aria_label = props.aria_label;
    let aria_haspopup = props.aria_haspopup;
    let expansion_state = props.expansion_state;
    let press_state = props.press_state;
    let lock_state = props.lock_state;
    let onclick = props.onclick;
    match props.state {
        SurfaceState::Interactive => rsx! {
            InteractiveSurface {
                icon,
                aria_label,
                aria_haspopup,
                expansion_state,
                press_state,
                lock_state,
                onclick,
            }
        },
        SurfaceState::Attention => rsx! {
            AttentionSurface {
                icon,
                aria_label,
                aria_haspopup,
                expansion_state,
                press_state,
                lock_state,
                onclick,
            }
        },
        SurfaceState::Clear => rsx! {
            ClearSurface {
                icon,
                aria_label,
                aria_haspopup,
                expansion_state,
                press_state,
                lock_state,
                onclick,
            }
        },
    }
}

assert_component!(ToolbarButtonSurface);

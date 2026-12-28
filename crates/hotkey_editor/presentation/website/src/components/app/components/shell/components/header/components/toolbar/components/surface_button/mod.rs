pub mod components;
mod model;
mod view;

pub use view::SurfaceButtonView;
mod state;

use components::attention_surface::AttentionSurface;
use components::clear_surface::ClearSurface;
use components::interactive_surface::InteractiveSurface;
use dioxus::prelude::{Element, component, rsx};
use model::SurfaceButtonModel;
pub use state::SurfaceState;
use tw_macro::assert_component;

#[component]
pub fn SurfaceButton(props: SurfaceButtonView) -> Element {
    let model = SurfaceButtonModel::from(&props);
    let icon = model.icon;
    let accessible_label = model.accessible_label;
    let popup_kind = model.popup_kind;
    let expansion_state = model.expansion_state;
    let press_state = model.press_state;
    let lock_state = model.lock_state;
    let click_handler = model.click_handler;
    match model.state {
        SurfaceState::Interaction => rsx! {
            InteractiveSurface {
                icon,
                accessible_label,
                popup_kind,
                expansion_state,
                press_state,
                lock_state,
                click_handler,
            }
        },
        SurfaceState::Attention => rsx! {
            AttentionSurface {
                icon,
                accessible_label,
                popup_kind,
                expansion_state,
                press_state,
                lock_state,
                click_handler,
            }
        },
        SurfaceState::Clear => rsx! {
            ClearSurface {
                icon,
                accessible_label,
                popup_kind,
                expansion_state,
                press_state,
                lock_state,
                click_handler,
            }
        },
    }
}

assert_component!(SurfaceButton);

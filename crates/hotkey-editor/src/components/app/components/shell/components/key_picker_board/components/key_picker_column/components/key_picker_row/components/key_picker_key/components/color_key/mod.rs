pub mod components;
mod model;
mod view;

pub use view::ColorKeyView;
mod state;

use components::available_key::AvailableKey;
use components::conflict_key::ConflictKey;
use components::current_key::CurrentKey;
use dioxus::prelude::{Element, component, rsx};
use model::ColorKeyModel;
use tw_macro::assert_component;

pub use state::ColorKeyState;

#[component]
pub fn ColorKey(props: ColorKeyModel) -> Element {
    let label = props.label;
    let lock_state = props.lock_state;
    let onclick = props.onclick;
    let tooltip_text = props.tooltip_text;
    let tooltip_placement = props.tooltip_placement;
    let tooltip_anchor = props.tooltip_anchor;
    match props.state {
        ColorKeyState::Available => {
            rsx! {
                AvailableKey {
                    label,
                    lock_state,
                    onclick,
                    tooltip_text,
                    tooltip_placement,
                    tooltip_anchor,
                }
            }
        }
        ColorKeyState::Current => {
            rsx! {
                CurrentKey {
                    label,
                    lock_state,
                    onclick,
                    tooltip_text,
                    tooltip_placement,
                    tooltip_anchor,
                }
            }
        }
        ColorKeyState::Conflict => {
            rsx! {
                ConflictKey {
                    label,
                    lock_state,
                    onclick,
                    tooltip_text,
                    tooltip_placement,
                    tooltip_anchor,
                }
            }
        }
    }
}

assert_component!(ColorKey);

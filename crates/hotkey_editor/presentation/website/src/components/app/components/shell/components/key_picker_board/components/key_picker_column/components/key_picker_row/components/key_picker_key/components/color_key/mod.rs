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
pub fn ColorKey(props: ColorKeyView) -> Element {
    let model = ColorKeyModel::from(&props);
    let label = model.label;
    let lock_state = model.lock_state;
    let click_handler = model.click_handler;
    let tooltip_text = model.tooltip_text;
    let tooltip_position = model.tooltip_position;
    let tooltip_anchor = model.tooltip_anchor;
    match model.state {
        ColorKeyState::Availability => {
            rsx! {
                AvailableKey {
                    label,
                    lock_state,
                    click_handler,
                    tooltip_text,
                    tooltip_position,
                    tooltip_anchor,
                }
            }
        }
        ColorKeyState::CurrentKey => {
            rsx! {
                CurrentKey {
                    label,
                    lock_state,
                    click_handler,
                    tooltip_text,
                    tooltip_position,
                    tooltip_anchor,
                }
            }
        }
        ColorKeyState::Conflict => {
            rsx! {
                ConflictKey {
                    label,
                    lock_state,
                    click_handler,
                    tooltip_text,
                    tooltip_position,
                    tooltip_anchor,
                }
            }
        }
    }
}

assert_component!(ColorKey);

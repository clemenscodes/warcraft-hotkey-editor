pub mod components;
mod model;
mod view;

pub use view::HotkeyBadgeView;
mod state;

use components::conflict_hotkey_badge::ConflictHotkeyBadge;
use components::normal_hotkey_badge::NormalHotkeyBadge;
use components::passive_hotkey_badge::PassiveHotkeyBadge;
use dioxus::prelude::{Element, component, rsx};
use model::HotkeyBadgeModel;
pub use state::HotkeyBadgeState;
use tw_macro::assert_component;

#[component]
pub fn HotkeyBadge(props: HotkeyBadgeView) -> Element {
    let model = HotkeyBadgeModel::from(&props);
    let letter = model.letter;
    match model.state {
        HotkeyBadgeState::Standard => {
            rsx! {
                NormalHotkeyBadge {
                    letter,
                }
            }
        }
        HotkeyBadgeState::Passivity => {
            rsx! {
                PassiveHotkeyBadge {
                    letter,
                }
            }
        }
        HotkeyBadgeState::Conflict => {
            rsx! {
                ConflictHotkeyBadge {
                    letter,
                }
            }
        }
    }
}

assert_component!(HotkeyBadge);

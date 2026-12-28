pub mod components;
mod model;
mod view;

pub use view::HotkeyConflictGridView;
mod style;

use components::hotkey_conflict_card::HotkeyConflictCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeyConflictGridModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeyConflictGrid(props: HotkeyConflictGridView) -> Element {
    let model = HotkeyConflictGridModel::from(&props);
    let conflicts = model.conflicts;
    let unit_identity = model.unit_identity;
    rsx! {
        div {
            class: CLASS,
            for conflict in conflicts {
                HotkeyConflictCard {
                    conflict,
                    unit_identity,
                }
            }
        }
    }
}

assert_component!(HotkeyConflictGrid);

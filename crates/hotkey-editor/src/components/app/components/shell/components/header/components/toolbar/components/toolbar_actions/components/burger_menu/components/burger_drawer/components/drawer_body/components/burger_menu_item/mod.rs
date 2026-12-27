pub mod components;
mod model;
mod view;

pub use view::BurgerMenuItemView;
mod state;

use components::active_menu_item::ActiveMenuItem;
use components::idle_menu_item::IdleMenuItem;
use components::primary_menu_item::PrimaryMenuItem;
use dioxus::prelude::{Element, component, rsx};
use model::BurgerMenuItemModel;
pub use state::BurgerItemState;
use tw_macro::assert_component;

#[component]
pub fn BurgerMenuItem(props: BurgerMenuItemModel) -> Element {
    let icon = props.icon;
    let label = props.label;
    let lock_state = props.lock_state;
    let role = props.role;
    let aria_haspopup = props.aria_haspopup;
    let expansion_state = props.expansion_state;
    let press_state = props.press_state;
    let aria_label = props.aria_label;
    let onclick = props.onclick;
    match props.state {
        BurgerItemState::Idle => rsx! {
            IdleMenuItem {
                icon,
                label,
                lock_state,
                role,
                aria_haspopup,
                expansion_state,
                press_state,
                aria_label,
                onclick,
            }
        },
        BurgerItemState::Active => rsx! {
            ActiveMenuItem {
                icon,
                label,
                lock_state,
                role,
                aria_haspopup,
                expansion_state,
                press_state,
                aria_label,
                onclick,
            }
        },
        BurgerItemState::Primary => rsx! {
            PrimaryMenuItem {
                icon,
                label,
                lock_state,
                role,
                aria_haspopup,
                expansion_state,
                press_state,
                aria_label,
                onclick,
            }
        },
    }
}

assert_component!(BurgerMenuItem);

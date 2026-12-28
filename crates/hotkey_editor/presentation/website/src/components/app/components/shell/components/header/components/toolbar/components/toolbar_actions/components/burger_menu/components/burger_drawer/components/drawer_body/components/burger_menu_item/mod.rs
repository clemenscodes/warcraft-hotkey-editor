pub mod components;
mod model;
mod view;

pub use view::BurgerMenuItemView;
mod state;

use components::idle_menu_item::IdleMenuItem;
use components::primary_menu_item::PrimaryMenuItem;
use dioxus::prelude::{Element, component, rsx};
use model::BurgerMenuItemModel;
pub use state::BurgerItemState;
use tw_macro::assert_component;

#[component]
pub fn BurgerMenuItem(props: BurgerMenuItemView) -> Element {
    let model = BurgerMenuItemModel::from(&props);
    let icon = model.icon;
    let label = model.label;
    let lock_state = model.lock_state;
    let role = model.role;
    let popup_kind = model.popup_kind;
    let expansion_state = model.expansion_state;
    let press_state = model.press_state;
    let accessible_label = model.accessible_label;
    let click_handler = model.click_handler;
    match model.state {
        BurgerItemState::Idleness => rsx! {
            IdleMenuItem {
                icon,
                label,
                lock_state,
                role,
                popup_kind,
                expansion_state,
                press_state,
                accessible_label,
                click_handler,
            }
        },
        BurgerItemState::Priority => rsx! {
            PrimaryMenuItem {
                icon,
                label,
                lock_state,
                role,
                popup_kind,
                expansion_state,
                press_state,
                accessible_label,
                click_handler,
            }
        },
    }
}

assert_component!(BurgerMenuItem);

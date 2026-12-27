mod data;
mod model;
mod presentation;
mod style;
mod view;

pub use view::BurgerUndoItemView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::BurgerMenuItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BurgerUndoItemModel;
use presentation::{BurgerUndoItemPresentation, use_burger_undo_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerUndoItem(props: BurgerUndoItemModel) -> Element {
    let BurgerUndoItemPresentation {
        icon,
        label,
        state,
        lock_state,
        role,
        onclick,
    } = use_burger_undo_item(&props);
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state,
                role,
                aria_haspopup: None,
                expansion_state: None,
                press_state: None,
                aria_label: None,
                onclick,
            }
        }
    }
}

assert_component!(BurgerUndoItem);

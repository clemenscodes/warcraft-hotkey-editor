mod data;
mod model;
mod presentation;
mod style;
mod view;

pub use view::UndoItemView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UndoItemModel;
use presentation::{UndoItemPresentation, use_undo_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UndoItem(props: UndoItemView) -> Element {
    let model = UndoItemModel::from(&props);
    let UndoItemPresentation {
        icon,
        label,
        state,
        lock_state,
        role,
        click_handler,
    } = use_undo_item(&model);
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state,
                role,
                popup_kind: None,
                expansion_state: None,
                press_state: None,
                accessible_label: None,
                click_handler,
            }
        }
    }
}

assert_component!(UndoItem);

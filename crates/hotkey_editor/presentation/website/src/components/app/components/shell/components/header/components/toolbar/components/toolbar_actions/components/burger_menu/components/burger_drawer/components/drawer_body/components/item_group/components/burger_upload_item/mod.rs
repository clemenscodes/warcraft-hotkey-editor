mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::information_dialogs::upload_information_dialog::UploadInformationDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{BurgerUploadItemPresentation, use_burger_upload_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerUploadItem() -> Element {
    let BurgerUploadItemPresentation {
        icon,
        label,
        state,
        role,
        open_state,
        click_handler,
        open_change_handler,
    } = use_burger_upload_item();
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role,
                popup_kind: None,
                expansion_state: None,
                press_state: None,
                accessible_label: None,
                click_handler,
            }
            UploadInformationDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(BurgerUploadItem);

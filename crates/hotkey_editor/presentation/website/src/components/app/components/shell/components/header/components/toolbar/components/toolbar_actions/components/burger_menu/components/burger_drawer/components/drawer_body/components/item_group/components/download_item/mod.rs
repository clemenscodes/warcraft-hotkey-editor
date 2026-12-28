mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::information_dialogs::download_information_dialog::DownloadInformationDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{DownloadItemPresentation, use_download_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DownloadItem() -> Element {
    let DownloadItemPresentation {
        icon,
        label,
        state,
        role,
        open_state,
        click_handler,
        open_change_handler,
    } = use_download_item();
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
            DownloadInformationDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(DownloadItem);

mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::info_dialogs::download_info_dialog::DownloadInfoDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{DownloadItemPresentation, use_download_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DownloadItem() -> Element {
    let DownloadItemPresentation {
        hidden,
        icon,
        label,
        state,
        role,
        open,
        onclick,
        on_open_change,
    } = use_download_item();
    if hidden {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role,
                aria_haspopup: None,
                expansion_state: None,
                press_state: None,
                aria_label: None,
                onclick,
            }
            DownloadInfoDialog {
                open,
                on_open_change,
            }
        }
    }
}

assert_component!(DownloadItem);

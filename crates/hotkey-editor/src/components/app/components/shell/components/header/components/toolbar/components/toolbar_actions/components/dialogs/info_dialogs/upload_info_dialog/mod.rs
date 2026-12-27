mod data;
mod model;
mod presentation;
mod view;

pub use view::UploadInfoDialogView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::info_dialogs::info_dialog::InfoDialog;
use dioxus::prelude::{Element, component, rsx};
use presentation::UploadInfoDialogPresentation;
use model::UploadInfoDialogModel;
use tw_macro::assert_component;

#[component]
pub fn UploadInfoDialog(props: UploadInfoDialogModel) -> Element {
    let UploadInfoDialogPresentation {
        open,
        on_open_change,
        title,
        intro,
        caution,
        primary_label,
        on_primary,
    } = UploadInfoDialogPresentation::from(&props);
    rsx! {
        InfoDialog {
            open,
            on_open_change,
            title,
            intro,
            caution,
            primary_label,
            on_primary,
        }
    }
}

assert_component!(UploadInfoDialog);

mod data;
mod model;
mod presentation;
mod view;

pub use view::DownloadInformationDialogView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::information_dialogs::information_dialog::InformationDialog;
use dioxus::prelude::{Element, component, rsx};
use model::DownloadInformationDialogModel;
use presentation::{use_download_information_dialog, DownloadInformationDialogPresentation};
use tw_macro::assert_component;

#[component]
pub fn DownloadInformationDialog(props: DownloadInformationDialogView) -> Element {
    let model = DownloadInformationDialogModel::from(&props);
    let DownloadInformationDialogPresentation {
        open_state,
        open_change_handler,
        title,
        introduction,
        caution,
        primary_label,
        primary_handler,
    } = use_download_information_dialog(&model);
    rsx! {
        InformationDialog {
            open_state,
            open_change_handler,
            title,
            introduction,
            caution,
            primary_label,
            primary_handler,
        }
    }
}

assert_component!(DownloadInformationDialog);

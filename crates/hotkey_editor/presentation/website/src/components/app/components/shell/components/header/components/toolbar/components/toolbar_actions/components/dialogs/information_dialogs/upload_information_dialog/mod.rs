mod data;
mod model;
mod presentation;
mod view;

pub use view::UploadInformationDialogView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::information_dialogs::information_dialog::InformationDialog;
use dioxus::prelude::{Element, component, rsx};
use presentation::UploadInformationDialogPresentation;
use model::UploadInformationDialogModel;
use tw_macro::assert_component;

#[component]
pub fn UploadInformationDialog(props: UploadInformationDialogView) -> Element {
    let model = UploadInformationDialogModel::from(&props);
    let UploadInformationDialogPresentation {
        open_state,
        open_change_handler,
        title,
        introduction,
        caution,
        primary_label,
        primary_handler,
    } = UploadInformationDialogPresentation::from(&model);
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

assert_component!(UploadInformationDialog);

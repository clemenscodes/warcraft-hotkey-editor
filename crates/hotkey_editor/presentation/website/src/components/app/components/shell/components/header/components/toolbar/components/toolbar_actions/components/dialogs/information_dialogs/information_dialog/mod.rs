pub mod components;
mod data;
mod model;
mod view;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::dialog_footer::DialogFooterView;
use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::information_dialog_body::InformationDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use model::InformationDialogModel;
use view::InformationDialogView;
use tw_macro::assert_component;

#[component]
pub fn InformationDialog(props: InformationDialogView) -> Element {
    let InformationDialogModel {
        open_state,
        open_change_handler,
        title,
        introduction,
        caution,
        primary_label,
        primary_handler,
    } = InformationDialogModel::from(&props);
    let body = InformationDialogBodyView {
        introduction,
        caution,
    };
    let footer = DialogFooterView {
        label: primary_label,
        click_handler: primary_handler,
    };
    rsx! {
        WarcraftDialog::<InformationDialogBodyView,DialogFooterView> {
            title,
            body,
            footer,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(InformationDialog);

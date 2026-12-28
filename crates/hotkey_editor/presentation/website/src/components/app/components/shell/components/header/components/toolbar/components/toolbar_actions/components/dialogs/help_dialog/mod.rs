pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::HelpDialogView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::dialog_footer::DialogFooterView;
use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::help_guide::HelpGuideView;
use dioxus::prelude::{Element, component, rsx};
use model::HelpDialogModel;
use presentation::HelpDialogPresentation;
use tw_macro::assert_component;

#[component]
pub fn HelpDialog(props: HelpDialogView) -> Element {
    let model = HelpDialogModel::from(&props);
    let HelpDialogPresentation {
        open_state,
        open_change_handler,
        dismiss_handler,
    } = HelpDialogPresentation::from(&model);
    let body = HelpGuideView;
    let footer = DialogFooterView {
        label: data::DISMISS_LABEL,
        click_handler: dismiss_handler,
    };
    rsx! {
        WarcraftDialog::<HelpGuideView,DialogFooterView> {
            title: data::TITLE,
            body,
            footer,
            open_state,
            open_change_handler,
        }
    }
}

assert_component!(HelpDialog);

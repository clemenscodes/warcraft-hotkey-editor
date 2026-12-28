pub mod components;
mod model;
mod presentation;
mod view;

pub use view::ToastView;

use components::error_toast_card::ErrorToastCard;
use components::information_toast_card::InformationToastCard;
use components::success_toast_card::SuccessToastCard;
use components::warning_toast_card::WarningToastCard;
use dioxus::prelude::{Element, component, rsx};
use model::ToastModel;
use presentation::use_toast_dismissal;
use toast_application::announcement::status::Status;
use tw_macro::assert_component;

#[component]
pub fn Toast(props: ToastView) -> Element {
    let model = ToastModel::from(&props);
    use_toast_dismissal(&model);
    let status = model.record.status();
    let record = model.record;
    let remove_handler = model.remove_handler;
    match status {
        Status::Success => rsx! {
            SuccessToastCard {
                record,
                remove_handler,
            }
        },
        Status::Error => rsx! {
            ErrorToastCard {
                record,
                remove_handler,
            }
        },
        Status::Warning => rsx! {
            WarningToastCard {
                record,
                remove_handler,
            }
        },
        Status::Information => rsx! {
            InformationToastCard {
                record,
                remove_handler,
            }
        },
    }
}

assert_component!(Toast);

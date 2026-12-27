pub mod components;
mod model;
mod presentation;
mod view;

pub use view::ToastView;

use components::error_toast_card::ErrorToastCard;
use components::info_toast_card::InfoToastCard;
use components::success_toast_card::SuccessToastCard;
use components::warning_toast_card::WarningToastCard;
use dioxus::prelude::{Element, component, rsx};
use model::ToastModel;
use presentation::use_toast_auto_dismiss;
use toast_application::announcement::status::Status;
use tw_macro::assert_component;

#[component]
pub fn Toast(props: ToastModel) -> Element {
    use_toast_auto_dismiss(&props);
    let status = props.record.status();
    let record = props.record;
    let on_remove = props.on_remove;
    match status {
        Status::Success => rsx! {
            SuccessToastCard {
                record,
                on_remove,
            }
        },
        Status::Error => rsx! {
            ErrorToastCard {
                record,
                on_remove,
            }
        },
        Status::Warning => rsx! {
            WarningToastCard {
                record,
                on_remove,
            }
        },
        Status::Information => rsx! {
            InfoToastCard {
                record,
                on_remove,
            }
        },
    }
}

assert_component!(Toast);

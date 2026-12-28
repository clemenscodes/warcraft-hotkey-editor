pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::CarriersDialogView;

use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::carriers_dialog_body::CarriersDialogBodyView;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use frame_infrastructure_region_dioxus::EmptyRegion;
use model::CarriersDialogModel;
use presentation::OpenCarriersDialog;
use presentation::use_carriers_dialog;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CarriersDialog(props: CarriersDialogView) -> Element {
    let model = CarriersDialogModel::from(&props);
    let dialog = use_carriers_dialog(&model);
    let Some(dialog) = dialog else {
        return rsx! {};
    };
    let OpenCarriersDialog {
        title,
        carriers,
        open_change_handler,
    } = dialog;
    let body = CarriersDialogBodyView { carriers };
    rsx! {
        div {
            class: CLASS,
            WarcraftDialog::<CarriersDialogBodyView,EmptyRegion> {
                title,
                body,
                open_state: true,
                open_change_handler,
            }
        }
    }
}

assert_component!(CarriersDialog);

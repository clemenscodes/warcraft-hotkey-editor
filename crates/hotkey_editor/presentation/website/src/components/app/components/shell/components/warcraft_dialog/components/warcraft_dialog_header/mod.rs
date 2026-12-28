pub mod components;
mod model;
mod view;

pub use view::WarcraftDialogHeaderView;

use components::dialog_header::DialogHeader;
use dioxus::prelude::{Element, EventHandler, component, rsx};
use model::WarcraftDialogHeaderModel;
use tw_macro::assert_component;

#[component]
pub fn WarcraftDialogHeader(props: WarcraftDialogHeaderView) -> Element {
    let model = WarcraftDialogHeaderModel::from(&props);
    let title = model.title;
    let close_handler = model.close_handler;
    let handle_close = EventHandler::new(move |()| close_handler.call(()));
    rsx! {
        DialogHeader {
            title,
            close_handler: handle_close,
        }
    }
}

assert_component!(WarcraftDialogHeader);

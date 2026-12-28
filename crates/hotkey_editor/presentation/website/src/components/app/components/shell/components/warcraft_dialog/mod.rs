pub mod components;
mod frame;
mod model;
mod style;
mod view;

pub use view::WarcraftDialogView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::body_scroll_lock::use_body_scroll_lock;
use browser_application::frame::Region;
use components::warcraft_dialog_header::WarcraftDialogHeaderView;
use dioxus::prelude::{Callback, Element, GlobalAttributesExtension, component, rsx};
use frame_infrastructure_container_dioxus::dialog::Dialog;
use frame::WarcraftDialogFrame;
use model::WarcraftDialogModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn WarcraftDialog<Body: Region<Output = Element>, Footer: Region<Output = Element>>(
    props: WarcraftDialogView<Body, Footer>,
) -> Element {
    let model = WarcraftDialogModel::from(&props);
    let title = model.title;
    let body = model.body;
    let footer = model.footer;
    let open_state = model.open_state;
    let open_change_handler = model.open_change_handler;
    use_body_scroll_lock();
    let close_handler: Callback<()> = Callback::new(move |()| open_change_handler.call(false));
    let header = WarcraftDialogHeaderView {
        title,
        close_handler,
    };
    let frame = WarcraftDialogFrame {
        header,
        body,
        footer,
    };
    rsx! {
        Dialog {
            frame,
            open_state: open_state,
            open_state_change: open_change_handler,
            class: CLASS,
            tabindex: "-1",
        }
    }
}

assert_component!(WarcraftDialog);

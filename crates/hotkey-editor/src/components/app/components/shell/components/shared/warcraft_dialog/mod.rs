pub mod components;
mod frame;
mod model;
mod style;
mod view;

pub use view::WarcraftDialogView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::shared::body_scroll_lock::use_body_scroll_lock;
use browser_application::frame::Region;
use components::warcraft_dialog_header::WarcraftDialogHeaderView;
use dioxus::prelude::*;
use frame_infrastructure_container_dioxus::dialog::Dialog;
use frame::WarcraftDialogFrame;
use model::WarcraftDialogModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn WarcraftDialog<Body: Region<Output = Element>, Footer: Region<Output = Element>>(
    props: WarcraftDialogModel<Body, Footer>,
) -> Element {
    let title = props.title;
    let body = props.body;
    let footer = props.footer;
    let open = props.open;
    let on_open_change = props.on_open_change;
    use_body_scroll_lock();
    let on_close: Callback<()> = Callback::new(move |()| on_open_change.call(false));
    let header = WarcraftDialogHeaderView { title, on_close };
    let frame = WarcraftDialogFrame {
        header,
        body,
        footer,
    };
    rsx! {
        Dialog {
            frame,
            open_state: open,
            open_state_change: on_open_change,
            class: CLASS,
            // The dialog takes the focus a click inside it lands on. Without this
            // the browser hands that focus to the nearest focusable element the
            // dialog sits inside, which counts as a click outside and dismisses it.
            tabindex: "-1",
        }
    }
}

assert_component!(WarcraftDialog);

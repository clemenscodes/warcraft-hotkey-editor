pub mod components;
mod model;
mod view;

pub use view::DialogHeaderView;
mod style;

use components::close_host::CloseHost;
use components::dialog_title::DialogTitle;
use components::leading_ornament::LeadingOrnament;
use components::trailing_ornament::TrailingOrnament;
use dioxus::prelude::{Element, EventHandler, MouseEvent, component, dioxus_elements, rsx};
use model::DialogHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DialogHeader(props: DialogHeaderModel) -> Element {
    let title = props.title.clone();
    let on_close = props.on_close;
    let onclick = EventHandler::new(move |_event: MouseEvent| on_close.call(()));
    rsx! {
        header {
            class: CLASS,
            LeadingOrnament {}
            DialogTitle {
                title,
            }
            TrailingOrnament {}
            CloseHost {
                onclick,
            }
        }
    }
}

assert_component!(DialogHeader);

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
pub fn DialogHeader(props: DialogHeaderView) -> Element {
    let model = DialogHeaderModel::from(&props);
    let title = model.title.clone();
    let close_handler = model.close_handler;
    let click_handler = EventHandler::new(move |_event: MouseEvent| close_handler.call(()));
    rsx! {
        header {
            class: CLASS,
            LeadingOrnament {}
            DialogTitle {
                title,
            }
            TrailingOrnament {}
            CloseHost {
                click_handler,
            }
        }
    }
}

assert_component!(DialogHeader);

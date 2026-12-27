mod model;
mod view;

pub use view::SwitchLabelView;
mod style;

use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::info_popover::InfoPopover;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SwitchLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SwitchLabel(props: SwitchLabelModel) -> Element {
    let text = props.text;
    let popover_text = props.popover_text;
    rsx! {
        span {
            class: CLASS,
            {text}
            InfoPopover {
                text: popover_text,
            }
        }
    }
}

assert_component!(SwitchLabel);

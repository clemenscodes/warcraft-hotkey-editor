mod model;
mod view;

pub use view::SwitchLabelView;
mod style;

use crate::components::app::components::shell::components::search_dialog_body::components::search_dialog_filters::components::information_popover::InformationPopover;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SwitchLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SwitchLabel(props: SwitchLabelView) -> Element {
    let model = SwitchLabelModel::from(&props);
    let text = model.text;
    let popover_text = model.popover_text;
    rsx! {
        span {
            class: CLASS,
            {text}
            InformationPopover {
                text: popover_text,
            }
        }
    }
}

assert_component!(SwitchLabel);

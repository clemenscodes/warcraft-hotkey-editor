mod model;
mod view;

pub use view::{SegmentChoice, SegmentedControlView};
mod style;

use crate::components::app::components::shell::components::editor_page::components::toggle_button::ToggleButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SegmentedControlModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SegmentedControl(props: SegmentedControlView) -> Element {
    let model = SegmentedControlModel::from(&props);
    let options = model.options;
    rsx! {
        div {
            class: CLASS,
            role: "group",
            for option in options {
                ToggleButton {
                    key: "{option.key}",
                    label: option.label,
                    activity: option.activity,
                    click_handler: option.pick_handler,
                }
            }
        }
    }
}

assert_component!(SegmentedControl);

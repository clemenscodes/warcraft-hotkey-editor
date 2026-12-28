pub mod components;
mod model;
mod style;
mod view;

pub use view::DialogFooterView;

use components::dialog_footer_button::DialogFooterButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DialogFooterModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DialogFooter(props: DialogFooterView) -> Element {
    let model = DialogFooterModel::from(&props);
    let label = model.label;
    let click_handler = model.click_handler;
    rsx! {
        footer {
            class: CLASS,
            DialogFooterButton {
                click_handler,
                label,
            }
        }
    }
}

assert_component!(DialogFooter);

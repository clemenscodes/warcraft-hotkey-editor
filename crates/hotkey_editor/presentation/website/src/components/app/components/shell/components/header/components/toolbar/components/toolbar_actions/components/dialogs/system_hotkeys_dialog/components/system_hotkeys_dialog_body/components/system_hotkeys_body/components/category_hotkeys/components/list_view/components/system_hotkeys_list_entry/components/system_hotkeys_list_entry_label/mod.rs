mod model;
mod view;

pub use view::SystemHotkeysListEntryLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SystemHotkeysListEntryLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysListEntryLabel(props: SystemHotkeysListEntryLabelView) -> Element {
    let model = SystemHotkeysListEntryLabelModel::from(&props);
    let text = model.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(SystemHotkeysListEntryLabel);

mod model;
mod view;

pub use view::InfoWarningView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InfoWarningModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InfoWarning(props: InfoWarningModel) -> Element {
    let Some(caution) = props.caution else {
        return rsx! {};
    };
    rsx! {
        p {
            class: CLASS,
            "{caution}"
        }
    }
}

assert_component!(InfoWarning);

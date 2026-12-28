mod model;
mod view;

pub use view::InformationWarningView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InformationWarningModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InformationWarning(props: InformationWarningView) -> Element {
    let model = InformationWarningModel::from(&props);
    let Some(caution) = model.caution else {
        return rsx! {};
    };
    rsx! {
        p {
            class: CLASS,
            "{caution}"
        }
    }
}

assert_component!(InformationWarning);

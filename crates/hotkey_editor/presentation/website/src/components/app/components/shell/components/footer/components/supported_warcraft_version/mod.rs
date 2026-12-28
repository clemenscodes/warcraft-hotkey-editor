mod model;
mod view;

pub use view::SupportedWarcraftVersionView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SupportedWarcraftVersionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SupportedWarcraftVersion(props: SupportedWarcraftVersionView) -> Element {
    let model = SupportedWarcraftVersionModel::from(&props);
    let label = model.label;
    let version = model.version;
    rsx! {
        span {
            class: CLASS,
            "{label} {version}"
        }
    }
}

assert_component!(SupportedWarcraftVersion);

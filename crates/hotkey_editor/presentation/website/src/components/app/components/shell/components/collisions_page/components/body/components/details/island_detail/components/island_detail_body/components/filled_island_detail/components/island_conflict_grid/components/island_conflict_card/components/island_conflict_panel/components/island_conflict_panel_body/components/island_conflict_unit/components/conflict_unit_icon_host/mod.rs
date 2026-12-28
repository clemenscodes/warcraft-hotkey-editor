pub mod components;
mod model;
mod view;

pub use view::ConflictUnitIconHostView;
mod style;

use components::conflict_unit_icon::ConflictUnitIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictUnitIconHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictUnitIconHost(props: ConflictUnitIconHostView) -> Element {
    let model = ConflictUnitIconHostModel::from(&props);
    let content = model.source.map(|source| {
        let source = Some(source);
        let alternative = model.alternative;
        rsx! {
            div {
                class: CLASS,
                ConflictUnitIcon {
                    source,
                    alternative,
                }
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(ConflictUnitIconHost);

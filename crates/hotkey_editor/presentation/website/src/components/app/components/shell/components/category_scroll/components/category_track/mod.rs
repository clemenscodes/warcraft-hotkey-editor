pub mod components;
mod model;
mod view;

pub use view::CategoryTrackView;
mod style;

use super::super::unit_kind_key;
use components::unit_category_section::UnitCategorySection;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CategoryTrackModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CategoryTrack(props: CategoryTrackView) -> Element {
    let model = CategoryTrackModel::from(&props);
    rsx! {
        div {
            class: CLASS,
            for group in model.groups {
                UnitCategorySection {
                    key: "{unit_kind_key(group.kind())}",
                    group,
                }
            }
        }
    }
}

assert_component!(CategoryTrack);

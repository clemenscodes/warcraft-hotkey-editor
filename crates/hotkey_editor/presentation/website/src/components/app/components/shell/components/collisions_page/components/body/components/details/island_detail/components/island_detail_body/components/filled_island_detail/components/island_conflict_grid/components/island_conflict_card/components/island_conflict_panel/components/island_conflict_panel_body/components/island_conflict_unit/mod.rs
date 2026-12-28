pub mod components;
mod model;
mod presentation;
mod view;

pub use view::IslandConflictUnitView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::conflict_object_code::ConflictObjectCode;
use components::conflict_unit_icon_host::ConflictUnitIconHost;
use components::island_conflict_unit_name::IslandConflictUnitName;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_island_conflict_unit;
use model::IslandConflictUnitModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IslandConflictUnit(props: IslandConflictUnitView) -> Element {
    let model = IslandConflictUnitModel::from(&props);
    let model = use_island_conflict_unit(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: model.click_handler,
            ConflictUnitIconHost {
                source: model.icon_source,
                alternative: model.icon_alternative,
            }
            IslandConflictUnitName {
                text: model.name,
            }
            ConflictObjectCode {
                object_identity: model.unit_identity,
            }
        }
    }
}

assert_component!(IslandConflictUnit);

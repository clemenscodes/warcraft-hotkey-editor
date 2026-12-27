pub mod components;
mod model;
mod presentation;
mod view;

pub use view::UnitCategorySectionView;

use components::unit_card::UnitCard;
use components::unit_category_heading::UnitCategoryHeading;
use dioxus::prelude::{Element, component, rsx};
use model::UnitCategorySectionModel;
use presentation::use_unit_category_section;
use tw_macro::assert_component;

#[component]
pub fn UnitCategorySection(props: UnitCategorySectionModel) -> Element {
    let model = use_unit_category_section(&props);
    let heading = model.heading;
    let collapse_state = model.collapse_state;
    let cards = model.cards;
    rsx! {
        UnitCategoryHeading {
            label: heading.label,
            collapse_state: heading.collapse_state,
            on_toggle: heading.on_toggle,
        }
        if !collapse_state {
            for entry in cards {
                UnitCard {
                    key: "{entry.unit_id.value()}",
                    unit_id: entry.unit_id,
                    display_name: entry.display_name.clone(),
                    icon_path: entry.icon_path.clone(),
                    unit_kind: entry.unit_kind,
                }
            }
        }
    }
}

assert_component!(UnitCategorySection);

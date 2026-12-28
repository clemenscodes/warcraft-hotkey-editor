pub mod components;
mod model;
mod presentation;
mod view;

pub use view::UnitCategorySectionView;

use components::category_heading::CategoryHeading;
use components::unit_card::UnitCard;
use dioxus::prelude::{Element, component, rsx};
use model::UnitCategorySectionModel;
use presentation::use_unit_category_section;
use tw_macro::assert_component;

#[component]
pub fn UnitCategorySection(props: UnitCategorySectionView) -> Element {
    let model = UnitCategorySectionModel::from(&props);
    let model = use_unit_category_section(&model);
    let heading = model.heading;
    let collapse_state = model.collapse_state;
    let cards = model.cards;
    rsx! {
        CategoryHeading {
            label: heading.label,
            collapse_state: heading.collapse_state,
            toggle_handler: heading.toggle_handler,
        }
        if !collapse_state {
            for entry in cards {
                UnitCard {
                    key: "{entry.unit_identity.text()}",
                    unit_identity: entry.unit_identity,
                    display_name: entry.display_name.clone(),
                    icon_path: entry.icon_path.clone(),
                    unit_kind: entry.unit_kind,
                }
            }
        }
    }
}

assert_component!(UnitCategorySection);

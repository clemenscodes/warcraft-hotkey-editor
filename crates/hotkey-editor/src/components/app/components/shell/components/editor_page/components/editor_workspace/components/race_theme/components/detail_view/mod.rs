pub mod components;
mod model;
pub mod presentation;
mod state;
mod style;

use components::detail_body::DetailBody;
use components::empty_unit_detail::EmptyUnitDetail;
use components::unit_detail_header::UnitDetailHeader;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_unit_detail_panel;
use state::{DetailViewModel, DetailViewView};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DetailView() -> Element {
    let model = match use_unit_detail_panel() {
        DetailViewView::Loaded(model) => *model,
        DetailViewView::Empty(message) => {
            return rsx! {
                EmptyUnitDetail {
                    message,
                }
            };
        }
    };
    let DetailViewModel {
        unit_name,
        unit_id,
        portrait_url,
        has_hero_attributes,
        grid_slots,
        override_target,
    } = model;
    rsx! {
        section {
            class: CLASS,
            UnitDetailHeader {
                unit_name,
                unit_id,
                portrait_url,
                has_hero_attributes,
            }
            DetailBody {
                grid_slots,
                override_target,
            }
        }
    }
}

assert_component!(DetailView);

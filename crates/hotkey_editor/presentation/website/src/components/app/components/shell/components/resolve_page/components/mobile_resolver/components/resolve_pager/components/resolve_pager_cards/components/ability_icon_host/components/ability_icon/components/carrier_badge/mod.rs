pub mod components;
mod model;
mod view;

pub use view::CarrierBadgeView;

use components::losing_carrier_badge::LosingCarrierBadge;
use components::winner_carrier_badge::WinnerCarrierBadge;
use dioxus::prelude::{Element, component, rsx};
use model::CarrierBadgeModel;
use tw_macro::assert_component;

#[component]
pub fn CarrierBadge(props: CarrierBadgeView) -> Element {
    let model = CarrierBadgeModel::from(&props);
    let count = model.count;
    match model.winner_state {
        true => rsx! {
            WinnerCarrierBadge {
                count,
            }
        },
        false => rsx! {
            LosingCarrierBadge {
                count,
            }
        },
    }
}

assert_component!(CarrierBadge);

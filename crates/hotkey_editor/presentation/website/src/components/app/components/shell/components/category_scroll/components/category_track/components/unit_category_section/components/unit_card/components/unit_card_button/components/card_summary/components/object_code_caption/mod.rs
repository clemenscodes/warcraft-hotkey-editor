pub mod components;
mod model;
mod view;

pub use view::ObjectIdentityCaptionView;
mod state;

use components::normal_unit_card_code::NormalUnitCardCode;
use components::selected_unit_card_code::SelectedUnitCardCode;
use dioxus::prelude::{Element, component, rsx};
use model::ObjectIdentityCaptionModel;
use state::UnitCardIdentityState;
use tw_macro::assert_component;

#[component]
pub fn ObjectCodeCaption(props: ObjectIdentityCaptionView) -> Element {
    let model = ObjectIdentityCaptionModel::from(&props);
    let unit_identity = model.unit_identity;
    match model.state() {
        UnitCardIdentityState::Standard => rsx! {
            NormalUnitCardCode {
                unit_identity,
            }
        },
        UnitCardIdentityState::Selection => rsx! {
            SelectedUnitCardCode {
                unit_identity,
            }
        },
    }
}

assert_component!(ObjectCodeCaption);

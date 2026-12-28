pub mod components;
mod model;
mod presentation;
mod view;

pub use view::CarrierCardView;
mod style;
use components::carrier_card_name::CarrierCardName;
use components::portrait_icon::PortraitIcon;
use components::source_object_code::SourceObjectCode;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CarrierCardModel;
use presentation::CarrierCardPresentation;
use presentation::use_carrier_card;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CarrierCard(props: CarrierCardView) -> Element {
    let model = CarrierCardModel::from(&props);
    let CarrierCardPresentation {
        icon_source,
        icon_alternative,
        click_handler,
        name,
        unit_identity,
    } = use_carrier_card(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            PortraitIcon {
                source: icon_source,
                alternative: icon_alternative,
            }
            CarrierCardName {
                text: name,
            }
            SourceObjectCode {
                unit_identity,
            }
        }
    }
}

assert_component!(CarrierCard);

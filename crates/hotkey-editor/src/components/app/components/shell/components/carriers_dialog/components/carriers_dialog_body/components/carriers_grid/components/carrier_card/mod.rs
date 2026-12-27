pub mod components;
mod model;
mod presentation;
mod view;

pub use view::CarrierCardView;
mod style;
use components::carrier_card_name::CarrierCardName;
use components::portrait_icon::PortraitIcon;
use components::source_object_id::SourceObjectId;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CarrierCardModel;
use presentation::CarrierCardPresentation;
use presentation::use_carrier_card;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CarrierCard(props: CarrierCardModel) -> Element {
    let CarrierCardPresentation {
        icon_src,
        icon_alt,
        onclick,
        name,
        unit_id,
    } = use_carrier_card(&props);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick,
            PortraitIcon {
                src: icon_src,
                alt: icon_alt,
            }
            CarrierCardName {
                text: name,
            }
            SourceObjectId {
                unit_id,
            }
        }
    }
}

assert_component!(CarrierCard);

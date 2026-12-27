mod frame;
mod model;
mod style;
mod view;

pub use view::PanelCardView;

use browser_application::frame::Region;
use dioxus::prelude::{Element, GlobalAttributesExtension, component, rsx};
use frame::PanelCardFrame;
use frame_infrastructure_container_dioxus::card::Card;
use model::PanelCardModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PanelCard<Body: Region<Output = Element>>(props: PanelCardModel<Body>) -> Element {
    let body = props.body;
    let frame = PanelCardFrame { body };
    rsx! {
        Card {
            frame,
            class: CLASS,
        }
    }
}

assert_component!(PanelCard);

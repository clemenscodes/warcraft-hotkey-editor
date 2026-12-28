mod frame;
mod model;
mod style;
mod view;

pub use view::DetailCardView;

use browser_application::frame::Region;
use dioxus::prelude::{Element, GlobalAttributesExtension, component, rsx};
use frame::DetailCardFrame;
use frame_infrastructure_container_dioxus::card::Card;
use model::DetailCardModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DetailCard<Body: Region<Output = Element>>(props: DetailCardView<Body>) -> Element {
    let model = DetailCardModel::from(&props);
    let body = model.body;
    let frame = DetailCardFrame { body };
    rsx! {
        Card {
            frame,
            class: CLASS,
        }
    }
}

assert_component!(DetailCard);

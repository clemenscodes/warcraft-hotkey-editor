pub mod components;
mod model;
mod view;

pub use view::NameLineView;

use components::link_move_name::LinkMoveName;
use components::plain_move_name::PlainMoveName;
use dioxus::prelude::{Element, component, rsx};
use model::NameLineModel;
use tw_macro::assert_component;

#[component]
pub fn NameLine(props: NameLineView) -> Element {
    let model = NameLineModel::from(&props);
    match model.link_state {
        true => {
            let text = model.text;
            rsx! {
                LinkMoveName {
                    text,
                }
            }
        }
        false => {
            let text = model.text;
            rsx! {
                PlainMoveName {
                    text,
                }
            }
        }
    }
}

assert_component!(NameLine);

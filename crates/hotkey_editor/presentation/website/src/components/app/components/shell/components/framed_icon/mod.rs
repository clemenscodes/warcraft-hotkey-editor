pub mod components;
mod icon_radius;
mod model;
mod view;

pub use view::FramedIconView;
mod state;

pub use icon_radius::IconRadius;

use components::card_glow_icon::CardGlowIcon;
use components::control_plain_icon::ControlPlainIcon;
use components::placeholder_icon::PlaceholderIcon;
use components::plain_icon::PlainIcon;
use components::tile_glow_icon::TileGlowIcon;
use dioxus::prelude::{Element, component, rsx};
use model::FramedIconModel;
use state::FramedIconStyle;
use tw_macro::assert_component;

#[component]
pub fn FramedIcon(props: FramedIconView) -> Element {
    let model = FramedIconModel::from(&props);
    let icon_style = FramedIconStyle::from(&model);
    match icon_style {
        FramedIconStyle::PlainTile => {
            let source = model.source.clone();
            let alternative = model.alternative.clone();
            rsx! {
                PlainIcon {
                    source,
                    alternative,
                }
            }
        }
        FramedIconStyle::TileGlow => {
            let source = model.source.clone();
            let alternative = model.alternative.clone();
            rsx! {
                TileGlowIcon {
                    source,
                    alternative,
                }
            }
        }
        FramedIconStyle::ControlPlain => {
            let source = model.source.clone();
            let alternative = model.alternative.clone();
            rsx! {
                ControlPlainIcon {
                    source,
                    alternative,
                }
            }
        }
        FramedIconStyle::CardGlow => {
            let source = model.source.clone();
            let alternative = model.alternative.clone();
            rsx! {
                CardGlowIcon {
                    source,
                    alternative,
                }
            }
        }
        FramedIconStyle::Placeholder => {
            let source = model.source.clone();
            let alternative = model.alternative.clone();
            rsx! {
                PlaceholderIcon {
                    source,
                    alternative,
                }
            }
        }
    }
}

assert_component!(FramedIcon);

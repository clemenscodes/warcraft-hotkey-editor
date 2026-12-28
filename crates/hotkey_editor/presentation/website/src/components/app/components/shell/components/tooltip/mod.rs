pub mod components;
mod model;
mod view;

pub use view::TooltipView;
mod state;

use components::{bottom_side, top_side};
use dioxus::prelude::{Element, component, rsx};
use model::TooltipModel;
pub use state::{TooltipAnchor, TooltipPosition};
use tw_macro::assert_component;

#[component]
pub fn Tooltip(props: TooltipView) -> Element {
    let model = TooltipModel::from(&props);
    if model.text.is_empty() {
        return rsx! {};
    }
    match model.tooltip_position {
        TooltipPosition::TopSide => match model.anchor {
            TooltipAnchor::LeftSide => {
                let text = model.text.clone();
                rsx! {
                    top_side::left_tooltip::LeftTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::Center => {
                let text = model.text.clone();
                rsx! {
                    top_side::center_tooltip::CenterTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::RightSide => {
                let text = model.text.clone();
                rsx! {
                    top_side::right_tooltip::RightTooltip {
                        text,
                    }
                }
            }
        },
        TooltipPosition::BottomSide => match model.anchor {
            TooltipAnchor::LeftSide => {
                let text = model.text.clone();
                rsx! {
                    bottom_side::left_tooltip::LeftTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::Center => {
                let text = model.text.clone();
                rsx! {
                    bottom_side::center_tooltip::CenterTooltip {
                        text,
                    }
                }
            }
            TooltipAnchor::RightSide => {
                let text = model.text.clone();
                rsx! {
                    bottom_side::right_tooltip::RightTooltip {
                        text,
                    }
                }
            }
        },
    }
}

assert_component!(Tooltip);
